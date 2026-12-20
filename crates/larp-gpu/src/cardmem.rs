//! The card's memory as one budget for the whole layer: what the system
//! allows, what the layer aims to stay under, and what each pool may be
//! asked to give up for it.
//!
//! The system accounts a budget of the card's own memory to the process and
//! does not refuse what goes past it: it moves the excess to the PC's
//! memory, the card then reads it from there, and frames take seconds until
//! the device is removed (two release runs on a card with a budget of
//! 7.1 GB, as a Series S: 11.8 and 13.6 GB in use at the removal). Nothing
//! of the title's sizes itself by the host's card (its budgets are constants
//! by console), so the bound is the layer's to keep. `crate::hostmem` is
//! the account of what each pool holds; this module is what is done with it.
//!
//! **The figures.** The system's budget and use ([`figures`]) are asked once
//! a frame and held: every reader in a frame goes by the same figures, and
//! a copy made on a title thread costs no call into the system. The launch
//! may name a lower budget (`larp run --card-budget`, [`ask`]): for a
//! card other programs share, and for a run on a large card that is to
//! behave as a small one.
//!
//! **The target** is the budget less a margin ([`Figures::target`]): the
//! system's budget moves by hundreds of MB while a title runs, and what no
//! pool names (the runtime's and the driver's own) grows with it. The layer
//! aims to keep the use at or under the target.
//!
//! **The classes.** A pool is of one class ([`Class`]), which says what is
//! done with it when the use nears the target, in this order:
//! - a cache is dropped (the kept mip textures, `crate::mips` `Store::trim`;
//!   free space of the layer's heaps);
//! - what can be placed in the PC's memory instead is placed there
//!   ([`may_place`], asked when a copy is made);
//! - the pager manages the stream budget. The active title hook applies
//!   the player's [`texture_drop`]. [`Pressure`] measures refusals and card
//!   pressure independently of that choice.
//! - the rest is required and is never refused.
//!
//! What was given up is counted in every build and said with the account's
//! line ([`line`]).

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

use crate::hostmem::Pool;

pub(crate) mod placeline;

/// What may be done with a pool's memory when the use nears the target
/// (module comment), in the order it is done.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub(crate) enum Class {
    /// Held to save work, made again from what the title or the layer still
    /// has: dropped first.
    Cache = 0,
    /// On the card for speed, with a variant in the PC's memory.
    Placeable,
    /// What the title streams, bounded by its own stream budget.
    TitleDemand,
    /// What the title's frame cannot do without.
    Required,
}

/// Every class, in [`Class`]'s order, with its name in the line.
pub(crate) const CLASSES: [(Class, &str); 4] = [
    (Class::Cache, "cache"),
    (Class::Placeable, "placeable"),
    (Class::TitleDemand, "the title's streaming"),
    (Class::Required, "required"),
];

/// The class of `pool`'s memory on the card. The streamed textures are two
/// classes in one pool: the kept ones are a cache, counted apart by the
/// caller (`crate::mips::kept_bytes`).
pub(crate) fn class(pool: Pool) -> Class {
    match pool {
        Pool::Streamed | Pool::Geometry => Class::TitleDemand,
        Pool::Copies | Pool::Bind => Class::Placeable,
        Pool::Textures
        | Pool::FedHeap
        | Pool::RayTracing
        | Pool::FrameGen
        | Pool::Sharpen
        | Pool::RayReconstruction
        | Pool::Upload
        | Pool::ReadBack
        | Pool::Diagnostics
        | Pool::AliasPool => Class::Required,
    }
}

/// The budget the launch asked for, in bytes; 0: the system's.
static ASKED: AtomicU64 = AtomicU64::new(0);
static PEAK_USED: AtomicU64 = AtomicU64::new(0);

/// The launch names a budget of the card's memory (`larp run
/// --card-budget`), in bytes: it takes the place of the system's where it
/// is lower. Call before the title runs.
pub fn ask(budget: Option<u64>) {
    let budget = budget.or_else(|| {
        std::env::var("LARP_CARD_BUDGET_MB")
            .ok()?
            .trim()
            .parse::<u64>()
            .ok()
            .filter(|mb| *mb > 0)?
            .checked_mul(1 << 20)
    });
    ASKED.store(budget.unwrap_or(0), Relaxed);
    if let Some(b) = budget {
        tracing::info!("card memory: requested budget {} MiB, limited by the system budget", b >> 20);
    }
}

/// The card's memory as the layer goes by it, in bytes.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Figures {
    /// The budget: the system's, or the launch's where that is lower.
    pub(crate) budget: u64,
    /// The system's own budget.
    pub(crate) system: u64,
    /// The card's own memory in use, by the system's count.
    pub(crate) used: u64,
}

impl Figures {
    /// What the layer aims to stay under: the budget less a thirty-second
    /// of it, at least [`MARGIN_LEAST`].
    /// (LarpCity PR #5691.)
    pub(crate) fn target(&self) -> u64 {
        self.budget.saturating_sub((self.budget / 32).max(MARGIN_LEAST))
    }

    /// The free space the streamed textures' heaps are held at while the
    /// use is near the target (`crate::mips` `Store::trim`): what the
    /// textures of the next frames take with no heap made. A sixteenth of
    /// the budget, between [`RESERVE_LEAST`] and [`RESERVE_MOST`].
    pub(crate) fn reserve(&self) -> u64 {
        (self.budget / 16).clamp(RESERVE_LEAST, RESERVE_MOST)
    }

    pub(crate) fn over_budget(&self) -> bool {
        self.budget != 0 && self.used > self.budget
    }
}

/// The least margin between the budget and the target. (A sixteenth of the
/// budget, at least 256 MB, held a 6 GB card at 4.7-4.8 GB of a budget of
/// 5226 MB that never moved, with streamed textures thinned for want of
/// room.)
/// (LarpCity PR #5691.)
const MARGIN_LEAST: u64 = 160 << 20;
/// The bounds of [`Figures::reserve`].
const RESERVE_LEAST: u64 = 256 << 20;
const RESERVE_MOST: u64 = 1 << 30;

/// How long figures are held when no frame begins (a load).
const HELD: Duration = Duration::from_millis(50);

/// The last look at the system: the frame and the time of it, what it
/// gave, and the bytes of the streamed textures' heaps then.
struct Look {
    frame: u64,
    at: Option<Instant>,
    figures: Option<Figures>,
    heaps: u64,
    placed: u64,
}

static LOOK: Mutex<Look> = Mutex::new(Look { frame: 0, at: None, figures: None, heaps: 0, placed: 0 });
// Separate from LOOKS, which is reset when statistics are logged (#4381).
static SAMPLE: AtomicU64 = AtomicU64::new(0);

/// Detect a new shared budget sample without taking `LOOK` on every texture release.
pub(crate) fn sample_id() -> u64 {
    SAMPLE.load(Relaxed)
}

/// Pair the sample and its ID under `LOOK`, including any refresh on this call.
pub(crate) fn sampled_figures() -> (u64, Option<Figures>) {
    let mut l = LOOK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    refresh_look(&mut l);
    (sample_id(), l.figures)
}

/// The figures of this frame, the streamed textures' heaps' bytes at the look
/// that gave them, and copies admitted by [`may_place`] since that sample.
fn look() -> (Option<Figures>, u64, u64) {
    let mut l = LOOK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    refresh_look(&mut l);
    (l.figures, l.heaps, l.placed)
}

fn refresh_look(l: &mut Look) {
    let frame = crate::frame::current();
    if l.at.is_some_and(|at| l.frame == frame && at.elapsed() < HELD) {
        return;
    }
    let asked = ASKED.load(Relaxed);
    l.figures = crate::host::host().and_then(|h| h.video_memory()).map(|[system, used, ..]| Figures {
        budget: if asked == 0 { system } else { system.min(asked) },
        system,
        used,
    });
    l.heaps = crate::texheap::bytes().map_or(0, |[heaps, _]| heaps);
    l.placed = 0;
    (l.frame, l.at) = (frame, Some(Instant::now()));
    SAMPLE.fetch_add(1, Relaxed);
    add(LOOKS, 1);
    if let Some(f) = l.figures {
        let old = PEAK_USED.fetch_max(f.used, Relaxed);
        if f.used >= 10 << 30 && old < 10 << 30 {
            tracing::warn!(card_mb = f.used >> 20, system_mb = f.system >> 20, target_mb = f.target() >> 20,
                "card memory: first sample at or above 10 GiB");
        }
        if f.used > f.target() {
            add(LOOKS_OVER, 1);
        }
    }
}

/// The card's memory as the layer goes by it this frame; `None`: the
/// system reports no figures.
pub(crate) fn figures() -> Option<Figures> {
    look().0
}

/// The texture detail the player asked for (`larp_game` `settings.rs`
/// `Target::TextureDetail`): how many levels below the title's choice every
/// streamed texture is asked for, 0 to 2. The title's own band choice is
/// replaced whole by one that takes this many bands off its answer
/// (`apps/larp` `hooks.rs` `stream_band`); the title then drops the
/// levels through its own jobs and sets its own views. Textures loaded
/// whole with their resource have no bands and keep every level.
static TEXTURE_DROP: AtomicU64 = AtomicU64::new(0);

/// Whether the title's band choice is the layer's (`stream_band` placed).
static TEXTURE_DROP_PLACED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The player's texture detail: `levels` below the title's choice.
pub fn ask_texture_drop(levels: u32) {
    let levels = levels.min(MOST_TEXTURE_DROP);
    if TEXTURE_DROP.swap(u64::from(levels), Relaxed) != u64::from(levels) {
        tracing::info!("card memory: streamed textures {levels} levels below the title's choice");
    }
}

/// The most levels [`ask_texture_drop`] takes: the bands are four, and the
/// coarsest stays.
const MOST_TEXTURE_DROP: u32 = 2;

/// The levels below the title's choice; read at every band the title
/// chooses.
pub fn texture_drop() -> u32 {
    TEXTURE_DROP.load(Relaxed) as u32
}

/// The levels below the title's choice for a texture the title put in
/// `band` (0 the coarsest, 3 the finest and nearest): the player's texture
/// detail, or the streaming pressure's where that asks for more
/// ([`Pressure`]). Called at every band the title chooses; the pressure is
/// stepped by the frame ([`pressure_tick`]), not here: the title chooses
/// bands only when it looks at a texture again, which may be seldom.
/// (LarpCity PR #5691.)
pub fn band_drop(band: u32) -> u32 {
    BAND_CALLS.fetch_add(1, Relaxed);
    texture_drop().max(adaptive_drop(PRESSURE_LEVEL.load(Relaxed) as u32, band))
}

/// Bands chosen since the start, for the pressure's periodic line.
static BAND_CALLS: AtomicU64 = AtomicU64::new(0);

/// The levels the streaming pressure `level` takes off a texture in `band`:
/// the farthest bands first, the nearest last, so what is in front of the
/// camera keeps its detail longest.
///
/// | level | bands 0-1 (far) | band 2 | band 3 (near) |
/// |-------|-----------------|--------|---------------|
/// | 0     | 0               | 0      | 0             |
/// | 1     | 1               | 0      | 0             |
/// | 2     | 1               | 1      | 0             |
/// | 3     | 2               | 1      | 1             |
/// | 4     | 2               | 2      | 2             |
/// (LarpCity PR #5691.)
pub(crate) fn adaptive_drop(level: u32, band: u32) -> u32 {
    let far = band <= 1;
    match level {
        0 => 0,
        1 => u32::from(far),
        2 => u32::from(band <= 2),
        3 => 1 + u32::from(far),
        _ => MOST_TEXTURE_DROP,
    }
}

/// Streaming pressure for reporting and the optional [`band_drop`] policy.
/// The stream_band hook in apps/larp reads only [`texture_drop`].
///
/// The title's streaming is sized for a console's memory. On a small card
/// its pool fills, and the title then retries the loads refused at the
/// pool's budget without end: tens of millions of refusals a minute, each
/// under its pager's lock, the CPU spent on them and the refused models
/// (roads, faces) and their lighting left out (#3080). Thinning far textures
/// gives that room back to what is near, which the title then streams by its
/// own jobs; its own priorities and prefetch by motion stay its own.
///
/// Stepped once a frame: up one level after [`RAISE_FRAMES`] frames in a row
/// with refusals at the pool's budget or the card's use past its target;
/// down one after a calm of [`LOWER_FRAMES`] frames (no refusals, the pool
/// under nine tenths of its budget, the card under its target), the calm
/// asked for doubling each time a lowering is undone soon after
/// ([`BOUNCE_FRAMES`]), up to [`MOST_BOUNCES`] doublings. A card with room
/// stays at level 0: nothing changes there.
/// (LarpCity PR #5691.)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Pressure {
    pub(crate) level: u32,
    /// Frames in a row under pressure, and calm.
    hot: u32,
    calm: u32,
    /// Lowerings undone soon after, which lengthen the calm asked for.
    bounces: u32,
    /// Frames since the last lowering (saturating).
    since_lower: u32,
}

/// One frame's figures for [`Pressure::step`].
/// (LarpCity PR #5691.)
#[derive(Debug, Clone, Copy)]
pub(crate) struct Sample {
    /// Hand-outs refused at the pool's budget or for room since the last step.
    pub(crate) refused: u64,
    /// The pool's use in thousandths of its budget.
    pub(crate) pool_milli: u64,
    /// The card's use is past the layer's target.
    pub(crate) card_over: bool,
    /// The card's use is past the DXGI OS budget itself (risk of WDDM PCIe paging).
    pub(crate) card_past_budget: bool,
}

pub(crate) const MOST_PRESSURE: u32 = 4;
/// The most the card past its target raises the pressure to (far and middle
/// bands thinned, the nearest whole).
const CARD_OVER_MOST: u32 = 2;
/// When actual card memory exceeds the OS DXGI budget, allow one extra step
/// (still keeping band 0 / nearest intact) to head off WDDM PCIe paging.
const CARD_PAST_BUDGET_MOST: u32 = 3;
const RAISE_FRAMES: u32 = 8;
const LOWER_FRAMES: u32 = 450;
const BOUNCE_FRAMES: u32 = 300;
const MOST_BOUNCES: u32 = 3;

impl Default for Pressure {
    fn default() -> Self {
        Self::NEW
    }
}

impl Pressure {
    /// At level 0, with no lowering behind it.
    const NEW: Pressure = Pressure { level: 0, hot: 0, calm: 0, bounces: 0, since_lower: u32::MAX };

    /// A texture waited past a heartbeat for the driver to page it in
    /// (`crate::paging`): the card is past its budget now, whatever its
    /// last figures said. The next [`step`](Self::step) under pressure
    /// raises at once instead of after [`RAISE_FRAMES`].
    pub(crate) fn paging_stalled(&mut self) {
        if self.level < MOST_PRESSURE {
            self.hot = self.hot.max(RAISE_FRAMES - 1);
        }
    }

    /// Steps by one frame's figures; the new level if it changed.
    pub(crate) fn step(&mut self, s: Sample) -> Option<u32> {
        self.since_lower = self.since_lower.saturating_add(1);
        // The card past its target raises only to CARD_OVER_MOST and holds
        // there: much of its use is no streamed texture's (the runtime's,
        // the title's targets and geometry), and thinning the near ones for
        // it would leave them blurred for good. Refusals raise to the top.
        let card_cap = if s.card_past_budget { CARD_PAST_BUDGET_MOST } else { CARD_OVER_MOST };
        let card_pressed = s.card_over && self.level < card_cap;
        let pressed = s.refused > 0 || card_pressed;
        if pressed {
            self.calm = 0;
            self.hot += 1;
            if self.hot >= RAISE_FRAMES && self.level < MOST_PRESSURE {
                self.hot = 0;
                if self.since_lower <= BOUNCE_FRAMES {
                    self.bounces = (self.bounces + 1).min(MOST_BOUNCES);
                }
                self.level += 1;
                return Some(self.level);
            }
            return None;
        }
        self.hot = 0;
        if s.pool_milli >= 900 || (s.card_over && self.level <= card_cap) {
            // Full but taking what it asks: hold.
            self.calm = 0;
            return None;
        }
        self.calm += 1;
        if self.level > 0 && self.calm >= LOWER_FRAMES << self.bounces {
            self.calm = 0;
            self.level -= 1;
            self.since_lower = 0;
            if self.level == 0 {
                self.bounces = self.bounces.saturating_sub(1);
            }
            return Some(self.level);
        }
        None
    }
}

/// Most recently reported pressure level.
static PRESSURE_LEVEL: AtomicU64 = AtomicU64::new(0);
/// The frame the pressure was last stepped in.
static PRESSURE_FRAME: AtomicU64 = AtomicU64::new(u64::MAX);
/// The pressure and the refusal count at its last step.
static PRESSURE: Mutex<(Pressure, u64)> = Mutex::new((Pressure::NEW, 0));
/// [`crate::paging::paging_stalls`] at the last step.
static PAGING_SEEN: AtomicU64 = AtomicU64::new(0);
/// A paging stall was seen: the next trim of idle card heaps
/// (`crate::heaps::trim_idle_card_spare`) lets every empty one go at once.
static URGENT_TRIM: AtomicBool = AtomicBool::new(false);

/// Whether a paging stall asked for an urgent trim since the last call.
pub(crate) fn take_urgent_trim() -> bool {
    URGENT_TRIM.swap(false, Relaxed)
}

/// Whether a new paging stall sheds VRAM now: the switch on
/// (`LARP_PAGING_SHED`) and the card at or past its target.
fn sheds_for_stall(new_stall: bool, on: bool, card: Option<Figures>) -> bool {
    new_stall && on && card.is_some_and(|f| f.used >= f.target())
}

/// Steps the pressure once for the title's frame `frame`; called as the
/// frame begins (`crate::frame`). A second call for the same frame does
/// nothing.
/// (LarpCity PR #5691: compaction cadence hook.)
pub(crate) fn pressure_tick(frame: u64) {
    let last = PRESSURE_FRAME.load(Relaxed);
    if last == frame || PRESSURE_FRAME.compare_exchange(last, frame, Relaxed, Relaxed).is_err() {
        return;
    }
    let Some((refused_total, used, budget)) = crate::pager::pressure_sample() else { return };
    let Ok(mut g) = PRESSURE.try_lock() else { return };
    let (p, seen) = &mut *g;
    let refused = refused_total.saturating_sub(*seen);
    *seen = refused_total;
    let stalls = crate::paging::paging_stalls();
    let new_stall = stalls > PAGING_SEEN.swap(stalls, Relaxed);
    let figs = figures();
    let paging_stalled = sheds_for_stall(new_stall, crate::perf_flags::paging_shed(), figs);
    if paging_stalled {
        p.paging_stalled();
        URGENT_TRIM.store(true, Relaxed);
    }
    let (card_over, card_past_budget) = (
        paging_stalled || figs.is_some_and(|f| f.used > f.target()),
        paging_stalled || figs.is_some_and(|f| f.used > f.budget),
    );
    let pool_milli = if budget == 0 { 0 } else { (u128::from(used) * 1000 / u128::from(budget)) as u64 };
    if frame % SUMMARY_FRAMES == 0 {
        summary(p.level, used, budget, refused, summary_refused_interval(refused_total));
    }
    let level_change = p.step(Sample { refused, pool_milli, card_over, card_past_budget });
    if let Some(level) = level_change {
        PRESSURE_LEVEL.store(u64::from(level), Relaxed);
        tracing::info!(
            level,
            pool_mb = used >> 20,
            budget_mb = budget >> 20,
            refused,
            card_over,
            configured_mip_drop = texture_drop(),
            adaptive_band_calls = BAND_CALLS.load(Relaxed),
            "streaming pressure: level {level} of {MOST_PRESSURE}"
        );
    }
    let current_level = p.level;
    drop(g);
    if paging_stalled {
        crate::heaps::trim_idle_card_spare();
    }
    // The pool's budget follows a new scene's demand while the card has room
    // (`crate::pager` "The elastic budget"), outside the pressure's lock.
    if let Some(f) = figs {
        crate::pager::elastic_tick(f.used, texture_heap_room, f.target());
    }
    emit_refusal_breakdown(frame, current_level, level_change.is_some(), used, budget, figs);
}

/// Free space in the texture heaps the pool's next textures are placed in,
/// less one heap (the allocator keeps one empty): room under the card's
/// target for the elastic budget (`crate::pager`).
/// (LarpCity PR #5691.)
fn texture_heap_room() -> u64 {
    crate::texheap::bytes().map_or(0, |[heaps, taken]| {
        heaps.saturating_sub(taken).saturating_sub(crate::texheap::block())
    })
}

/// Frames between two [`summary`] lines (about half a minute at 30).
const SUMMARY_FRAMES: u64 = 900;
const REFUSAL_REPORT_MIN_FRAMES: u64 = 150;

struct RefusalTelemetryState {
    prev_pager: crate::pager::RefusalSnapshot,
    prev_mips: crate::mips::CompletionSnapshot,
    prev_no_room: u64,
    prev_summary_refused: u64,
    last_report_frame: u64,
    last_report_at: Option<Instant>,
}

static REFUSAL_TELEMETRY: Mutex<Option<RefusalTelemetryState>> = Mutex::new(None);

fn should_emit_refusal_report(
    frame: u64,
    last_report_frame: u64,
    level_changed: bool,
    refused_delta: u64,
    no_room_delta: u64,
) -> bool {
    if level_changed {
        return true;
    }
    if frame.is_multiple_of(SUMMARY_FRAMES) && (refused_delta > 0 || no_room_delta > 0) {
        return true;
    }
    refused_delta > 0 && frame.saturating_sub(last_report_frame) >= REFUSAL_REPORT_MIN_FRAMES
}

fn emit_refusal_breakdown(
    frame: u64,
    level: u32,
    level_changed: bool,
    pool_used: u64,
    pool_budget: u64,
    figures: Option<Figures>,
) {
    let mut guard = REFUSAL_TELEMETRY.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let state = guard.get_or_insert_with(|| {
        let prev_pager = crate::pager::refusal_snapshot(false);
        RefusalTelemetryState {
            prev_summary_refused: prev_pager.refused_total,
            prev_pager,
            prev_mips: crate::mips::completion_snapshot(false),
            prev_no_room: crate::mips::compacted()[3],
            last_report_frame: frame,
            last_report_at: Some(Instant::now()),
        }
    });
    let pager_peek = crate::pager::refusal_snapshot(false);
    let no_room_now = crate::mips::compacted()[3];
    let refused_delta = pager_peek.refused_total.saturating_sub(state.prev_pager.refused_total);
    let no_room_delta = no_room_now.saturating_sub(state.prev_no_room);
    if !should_emit_refusal_report(frame, state.last_report_frame, level_changed, refused_delta, no_room_delta) {
        return;
    }
    let pager_now = crate::pager::refusal_snapshot(true);
    let mips_now = crate::mips::completion_snapshot(true);
    let dt_ms = state
        .last_report_at
        .map_or(0, |t| t.elapsed().as_millis().min(u128::from(u64::MAX)) as u64);

    let budget_map = pager_now.budget_map.saturating_sub(state.prev_pager.budget_map);
    let budget_small = pager_now.budget_small.saturating_sub(state.prev_pager.budget_small);
    let budget_overflow = pager_now.budget_overflow.saturating_sub(state.prev_pager.budget_overflow);
    let room_block = pager_now.room_block.saturating_sub(state.prev_pager.room_block);
    let room_commit_block = pager_now.room_commit_block.saturating_sub(state.prev_pager.room_commit_block);
    let room_small_slot = pager_now.room_small_slot.saturating_sub(state.prev_pager.room_small_slot);
    let room_commit_small = pager_now.room_commit_small.saturating_sub(state.prev_pager.room_commit_small);
    let rolled_back_maps = pager_now.rolled_back_maps.saturating_sub(state.prev_pager.rolled_back_maps);
    let kind_budget = pager_now.kind_budget.saturating_sub(state.prev_pager.kind_budget);
    let kind_cpu_slots = pager_now.kind_cpu_slots.saturating_sub(state.prev_pager.kind_cpu_slots);
    let kind_gpu_slots = pager_now.kind_gpu_slots.saturating_sub(state.prev_pager.kind_gpu_slots);
    let spin_streaks = pager_now.spin_streaks.saturating_sub(state.prev_pager.spin_streaks);
    let spin_waits = pager_now.spin_waits.saturating_sub(state.prev_pager.spin_waits);
    let spin_wait_us = pager_now.spin_wait_us.saturating_sub(state.prev_pager.spin_wait_us);
    let req_maps = pager_now.req_maps.saturating_sub(state.prev_pager.req_maps);
    let req_bytes = pager_now.req_bytes.saturating_sub(state.prev_pager.req_bytes);
    let req_small_chunks = pager_now.req_small_chunks.saturating_sub(state.prev_pager.req_small_chunks);
    let req_big_chunks = pager_now.req_big_chunks.saturating_sub(state.prev_pager.req_big_chunks);
    let req_le_64k = pager_now.req_le_64k.saturating_sub(state.prev_pager.req_le_64k);
    let req_le_1m = pager_now.req_le_1m.saturating_sub(state.prev_pager.req_le_1m);
    let req_le_4m = pager_now.req_le_4m.saturating_sub(state.prev_pager.req_le_4m);
    let req_gt_4m = pager_now.req_gt_4m.saturating_sub(state.prev_pager.req_gt_4m);

    let growth_reserve_ticks = pager_now.growth_counts[crate::pager::GrowthReason::BlockedReserve as usize]
        .saturating_sub(state.prev_pager.growth_counts[crate::pager::GrowthReason::BlockedReserve as usize]);
    let growth_ceiling_ticks = pager_now.growth_counts[crate::pager::GrowthReason::BlockedCeiling as usize]
        .saturating_sub(state.prev_pager.growth_counts[crate::pager::GrowthReason::BlockedCeiling as usize]);
    let growth_non_budget_ticks = pager_now.growth_counts[crate::pager::GrowthReason::NonBudgetOnly as usize]
        .saturating_sub(state.prev_pager.growth_counts[crate::pager::GrowthReason::NonBudgetOnly as usize]);
    let growth_step_ticks = pager_now.growth_counts[crate::pager::GrowthReason::GrewStep as usize]
        .saturating_sub(state.prev_pager.growth_counts[crate::pager::GrowthReason::GrewStep as usize])
        + pager_now.growth_counts[crate::pager::GrowthReason::GrewPartial as usize]
            .saturating_sub(state.prev_pager.growth_counts[crate::pager::GrowthReason::GrewPartial as usize]);

    let mip_complete = mips_now.complete_count.saturating_sub(state.prev_mips.complete_count);
    let mip_complete_us = mips_now.complete_us.saturating_sub(state.prev_mips.complete_us);
    let mip_upgrades = mips_now.upgrade_opened.saturating_sub(state.prev_mips.upgrade_opened);
    let mip_drops = mips_now.drop_opened.saturating_sub(state.prev_mips.drop_opened);
    let mip_aborted = mips_now.aborted_changes.saturating_sub(state.prev_mips.aborted_changes);
    let mip_mean_ms = if mip_complete == 0 {
        0.0
    } else {
        (mip_complete_us as f64 / mip_complete as f64) / 1000.0
    };

    let (card_mb, dxgi_budget_mb, target_mb, headroom_mb) = figures.map_or((0, 0, 0, 0), |f| {
        let target = f.target();
        (
            f.used >> 20,
            f.system >> 20,
            target >> 20,
            target.saturating_sub(f.used) >> 20,
        )
    });
    let growth_reason = crate::pager::GrowthReason::from_raw(pager_now.last_growth_reason).as_str();

    tracing::info!(
        frame,
        dt_ms,
        level,
        refused_total_delta = pager_now.refused_total.saturating_sub(state.prev_pager.refused_total),
        refused_budget_delta = pager_now.refused_for_budget.saturating_sub(state.prev_pager.refused_for_budget),
        budget_map,
        budget_small,
        budget_overflow,
        room_block,
        room_commit_block,
        room_small_slot,
        room_commit_small,
        rolled_back_maps,
        kind_budget,
        kind_cpu_slots,
        kind_gpu_slots,
        spin_streaks,
        spin_waits,
        spin_wait_ms = spin_wait_us / 1000,
        req_maps,
        req_mb = req_bytes >> 20,
        req_max_kb = pager_now.req_max_bytes >> 10,
        req_small_chunks,
        req_big_chunks,
        req_le_64k,
        req_le_1m,
        req_le_4m,
        req_gt_4m,
        pool_mb = pool_used >> 20,
        pool_budget_mb = pool_budget >> 20,
        next_budget_mb = pager_now.last_next_budget >> 20,
        ceiling_mb = pager_now.last_ceiling >> 20,
        growth_reason,
        growth_step_ticks,
        growth_reserve_ticks,
        growth_ceiling_ticks,
        growth_non_budget_ticks,
        card_mb,
        dxgi_budget_mb,
        target_mb,
        headroom_mb,
        reserve_mb = crate::pager::auto::MANAGED_RESERVE >> 20,
        no_room_delta,
        mip_complete,
        mip_mean_ms = format_args!("{mip_mean_ms:.2}"),
        mip_max_ms = mips_now.complete_max_us / 1000,
        mip_upgrades,
        mip_drops,
        mip_aborted,
        "streaming refusals breakdown"
    );

    state.prev_pager = pager_now;
    state.prev_mips = mips_now;
    state.prev_no_room = no_room_now;
    state.last_report_frame = frame;
    state.last_report_at = Some(Instant::now());
}

fn summary_refused_interval(refused_total: u64) -> u64 {
    let mut guard = REFUSAL_TELEMETRY.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let state = guard.get_or_insert_with(|| RefusalTelemetryState {
        prev_pager: crate::pager::refusal_snapshot(false),
        prev_mips: crate::mips::completion_snapshot(false),
        prev_no_room: crate::mips::compacted()[3],
        prev_summary_refused: refused_total,
        last_report_frame: crate::frame::current(),
        last_report_at: Some(Instant::now()),
    });
    let delta = refused_total.saturating_sub(state.prev_summary_refused);
    state.prev_summary_refused = refused_total;
    delta
}

/// The card's memory in one line, in every build: the use against the
/// budget and target, the streamed textures' heaps and what they hold, the
/// compaction (`crate::mips` `compact`), the pool and the pressure. The
/// figures a run on a small card is judged by.
/// (LarpCity PR #5691.)
fn summary(level: u32, pool: u64, pool_budget: u64, refused: u64, refused_interval: u64) {
    let mb = |b: u64| b >> 20;
    let Some(f) = figures() else { return };
    let (heaps, taken) = crate::texheap::blocks()
        .zip(crate::texheap::bytes())
        .map_or((0, 0), |([_, pooled, all], [_, taken])| (pooled, taken.saturating_sub(all.saturating_sub(pooled))));
    let [moved, moved_bytes, dropped, no_room] = crate::mips::compacted();
    let a = crate::hostmem::now();
    let pools = a
        .largest(crate::hostmem::Place::Card)
        .iter()
        .map(|(pool, bytes)| format!("{pool:?} {}", mb(*bytes)))
        .collect::<Vec<_>>()
        .join(", ");
    let free = mb(a.free[crate::hostmem::Place::Card as usize]);
    let [placed, placed_hosted, placed_bytes] = crate::resource::placed_census();
    tracing::info!(
        pools = %pools,
        free_in_layer_heaps_mb = free,
        placed_textures = placed,
        placed_hosted,
        placed_hosted_mb = mb(placed_bytes),
        placed_evicted_held = crate::resource::placed_evicted_held(),
        card_mb = mb(f.used),
        peak_card_mb = mb(PEAK_USED.load(Relaxed)),
        system_budget_mb = mb(f.system),
        pending_heap_release_mb = mb(crate::heaps::pending_release()),
        budget_mb = mb(f.budget),
        target_mb = mb(f.target()),
        heaps_mb = mb(heaps),
        taken_mb = mb(taken),
        kept_mb = mb(crate::mips::kept_bytes()),
        moved,
        moved_mb = mb(moved_bytes),
        dropped,
        no_room,
        pool_mb = mb(pool),
        pool_budget_mb = mb(pool_budget),
        refused,
        refused_interval,
        level,
        // (Each host pipeline's code lies in the card's memory in no pool:
        // what the driver holds grows with them.)
        pipelines = { let [made, loaded, ..] = crate::pipeline::host_counts(); made + loaded },
        "card memory summary"
    );
}

/// The streaming pressure's level now, for the menu and the panel.
/// (LarpCity PR #5691.)
pub fn pressure_level() -> u32 {
    PRESSURE_LEVEL.load(Relaxed) as u32
}

/// The title's band choice is the layer's: [`ask_texture_drop`] reaches it.
pub fn texture_drop_placed() {
    TEXTURE_DROP_PLACED.store(true, Relaxed);
}

/// The texture detail's line for the menu: empty when it takes effect.
pub fn texture_drop_status() -> String {
    if TEXTURE_DROP_PLACED.load(Relaxed) {
        String::new()
    } else {
        larp_core::i18n::text("status.texture_drop_inactive").to_owned()
    }
}

/// Whether the streamed textures' heaps may grow by `bytes`.
/// With no figures, they may.
pub(crate) fn may_grow(bytes: u64) -> bool {
    growth_sample().is_none_or(|(f, placed, grown)| growth_fits(f, placed, grown, bytes))
}

fn growth_sample() -> Option<(Figures, u64, u64)> {
    let (f, at_look, placed) = look();
    let f = f?;
    let placed = if crate::perf_flags::grow_counts_copies() { placed } else { 0 };
    let grown = crate::texheap::bytes().map_or(0, |[heaps, _]| heaps.saturating_sub(at_look));
    Some((f, placed, grown))
}

fn growth_used(f: Figures, placed: u64, grown: u64) -> u128 {
    u128::from(f.used) + u128::from(placed) + u128::from(grown)
}

fn growth_fits(f: Figures, placed: u64, grown: u64, bytes: u64) -> bool {
    growth_used(f, placed, grown) + u128::from(bytes) <= u128::from(f.target())
}

fn room_after_growth(f: Figures, placed: u64, grown: u64) -> u64 {
    u128::from(f.target()).saturating_sub(growth_used(f, placed, grown)) as u64
}

/// A pressure hint for optional speculative work.
pub(crate) fn growth_room() -> Option<u64> {
    growth_sample().map(|(f, placed, grown)| room_after_growth(f, placed, grown))
}

/// Whether a copy of title memory of `bytes` may be made in the card's
/// memory instead of the PC's (`crate::shadow`): with it the use stays
/// under four fifths of the budget ([`placement_cap`]). Copies are made as
/// the world loads, before its textures and targets are on the card: the
/// fifth is theirs.
/// With no figures, it may. What was allowed since the frame's look is
/// counted with the use: a load makes many copies between two looks.
pub(crate) fn may_place(bytes: u64) -> bool {
    let mut look = LOOK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    refresh_look(&mut look);
    let Some(f) = look.figures else { return true };
    if bytes > placement_room_since(f, look.placed, upscaler_on()) {
        return false;
    }
    look.placed += bytes;
    true
}

fn placement_room_since(f: Figures, placed: u64, upscaler: bool) -> u64 {
    placement_cap(f.budget, upscaler).saturating_sub(f.used.saturating_add(placed))
}

/// What the copies leave on a card under [`SHARE_UNDER`] for Ray
/// Reconstruction or frame generation, past the fifth: their own targets
/// and input copies, and what NGX and Streamline make for themselves, which
/// no pool names. An estimate, not a measurement: at a 1440p render the
/// guides are about 100 MB and frame generation's input copies 30 to 45 MB
/// a frame held, and the runtimes' own share is not reported.
const UPSCALER_ROOM: u64 = 512 << 20;

/// The use the copies placed on the card may bring the card's to: four
/// fifths of the budget, less [`UPSCALER_ROOM`] on a card under
/// [`SHARE_UNDER`] with Ray Reconstruction or frame generation on. A copy
/// past it is placed in the PC's memory, which costs reads over the bus;
/// past the budget the system pages and the device is removed.
fn placement_cap(budget: u64, upscaler: bool) -> u64 {
    let cap = budget / 10 * 8;
    if upscaler && budget < SHARE_UNDER { cap.saturating_sub(UPSCALER_ROOM) } else { cap }
}

/// Whether Ray Reconstruction or frame generation is on, so takes card
/// memory of its own ([`placement_cap`]).
fn upscaler_on() -> bool {
    crate::rr::ready() || crate::dlssfg::generated_each() > 0
}

fn placement_room() -> u64 {
    let mut look = LOOK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    refresh_look(&mut look);
    look.figures.map_or(0, |f| placement_room_since(f, look.placed, upscaler_on()))
}

/// Whether the host copies of the title's alias pool share memory as the
/// title's resources share pages (`crate::poolheap`): on a card whose
/// budget is under [`ALIAS_SHARE_UNDER`] (cards up to 16 GB).
pub(crate) fn share_pool() -> bool {
    static ASKED: std::sync::LazyLock<Option<bool>> =
        std::sync::LazyLock::new(|| match std::env::var("LARP_ALIAS_SHARE").as_deref() {
            Ok("1") => Some(true),
            Ok("0") => Some(false),
            _ => None,
        });
    // By the first figures there are, and then for the run: the budget
    // moves while the title runs, and a pool laid out is not taken apart.
    static BY_BUDGET: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    ASKED.unwrap_or_else(|| match BY_BUDGET.get() {
        Some(&share) => share,
        None => figures().is_some_and(|f| *BY_BUDGET.get_or_init(|| f.budget < ALIAS_SHARE_UNDER)),
    })
}

/// Whether the card's budget is under [`SHARE_UNDER`] (e.g. 8 GB GPUs),
/// independent of `LARP_ALIAS_SHARE`: used to pick smaller streamed-texture
/// pool blocks to curb heap slack and WDDM paging near the VRAM budget.
pub(crate) fn tight_budget() -> bool {
    static TIGHT: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    match TIGHT.get() {
        Some(&tight) => tight,
        None => figures().is_some_and(|f| *TIGHT.get_or_init(|| f.budget < SHARE_UNDER)),
    }
}

/// The budget under which tight-budget choices apply (cards under 10 GiB).
const SHARE_UNDER: u64 = 10 << 30;
/// Alias-pool host copies share memory up to 16 GB (`jaxe` fork).
const ALIAS_SHARE_UNDER: u64 = 17 << 30;

// What was given up and what went past the target, since the last line.
const LOOKS: usize = 0;
const LOOKS_OVER: usize = 1;
/// Kept textures dropped for the target, and their bytes.
pub(crate) const KEPT_DROPPED: usize = 2;
pub(crate) const KEPT_DROPPED_BYTES: usize = 3;
/// Textures placed in a heap made past the target (no room in the heaps
/// there were), and textures larger than a heap, given one of their own.
pub(crate) const PAST_TARGET: usize = 4;
pub(crate) const OWN_HEAP: usize = 5;
/// Streamed textures placed; those of them placed on 4 KiB, and the bytes
/// that took less than the default alignment would have
/// (`crate::texheap`).
pub(crate) const PLACED: usize = 6;
pub(crate) const PLACED_SMALL: usize = 7;
pub(crate) const PLACED_SMALL_SAVED: usize = 8;
const COUNTS: usize = 9;

static COUNT: [AtomicU64; COUNTS] = [const { AtomicU64::new(0) }; COUNTS];

/// Counts `n` of `what` (one of the constants above).
pub(crate) fn add(what: usize, n: u64) {
    COUNT[what].fetch_add(n, Relaxed);
}

/// The budget's part of the account's line (`crate::hostmem` `line`), with
/// `kept` bytes of kept textures and the account `a`; the counts are since
/// the last call.
pub(crate) fn line(a: &crate::hostmem::Account, kept: u64) -> String {
    let c: [u64; COUNTS] = std::array::from_fn(|i| COUNT[i].swap(0, Relaxed));
    let mb = |b: u64| b >> 20;
    let Some(f) = figures() else {
        return "; the card's budget: the system reports no figures, so nothing is bounded".to_owned();
    };
    let mut by = [0u64; CLASSES.len()];
    for (pool, bytes) in a.largest(crate::hostmem::Place::Card) {
        by[class(pool) as usize] += bytes;
    }
    // The kept textures are the streamed pool's cache; the heaps' free
    // space is nobody's.
    let kept = kept.min(by[Class::TitleDemand as usize]);
    by[Class::TitleDemand as usize] -= kept;
    by[Class::Cache as usize] += kept + a.free[crate::hostmem::Place::Card as usize];
    let named: u64 = by.iter().sum();
    by[Class::Required as usize] += f.used.saturating_sub(named);
    let classes = CLASSES.iter().map(|&(class, name)| format!("{name} {}", mb(by[class as usize]))).collect::<Vec<_>>().join(", ");
    let heaps = crate::texheap::blocks().map_or(String::new(), |[blocks, pooled, all]| {
        let taken = crate::texheap::bytes().map_or(0, |[_, taken]| taken.saturating_sub(all.saturating_sub(pooled)));
        let [moved, moved_bytes, dropped, no_room] = crate::mips::compacted();
        format!(
            "; the streamed textures' heaps: {blocks} blocks ({} MB pooled, {} MB of them taken), {} MB in heaps of one \
             texture; compacted since the start: {moved} textures moved ({} MB), {dropped} kept ones dropped from \
             sparse heaps, {no_room} moves with no room",
            mb(pooled),
            mb(taken),
            mb(all.saturating_sub(pooled)),
            mb(moved_bytes)
        )
    });
    format!(
        "; the card's budget: target {} of a budget of {}{}, the use {} it by {}; by class: {classes} (what no pool names \
         is with the required){heaps}; since the last line: {} of {} looks over the target, {} kept textures dropped for \
         it ({} MB), {} textures placed in a heap made past it, {} given a heap of their own; of {} streamed textures \
         placed {} on 4 KiB, {} MB less than at 64 KiB",
        mb(f.target()),
        mb(f.budget),
        if f.budget < f.system { " (--card-budget)" } else { "" },
        if f.used > f.target() { "over" } else { "under" },
        mb(f.used.abs_diff(f.target())),
        c[LOOKS_OVER],
        c[LOOKS],
        c[KEPT_DROPPED],
        mb(c[KEPT_DROPPED_BYTES]),
        c[PAST_TARGET],
        c[OWN_HEAP],
        c[PLACED],
        c[PLACED_SMALL],
        mb(c[PLACED_SMALL_SAVED]),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const GIB: u64 = 1 << 30;
    /// A Series S-like budget: what the system gives an 8 GB card.
    const EIGHT_GB_BUDGET: u64 = 71 * GIB / 10;

    #[test]
    fn texture_growth_counts_copies_admitted_since_the_sample() {
        let f = Figures { budget: 8 * GIB, system: 8 * GIB, used: 6 * GIB };
        let block = 128 << 20;
        let placed = 64 << 20;
        let grown = f.target() - f.used - placed - block;
        assert_eq!(room_after_growth(f, placed, grown), block);
        assert_eq!(room_after_growth(f, 0, grown), block + placed);
        assert_eq!(room_after_growth(f, u64::MAX, grown), 0);
        assert!(!growth_fits(f, u64::MAX, grown, 0));
        assert!(growth_fits(f, placed, grown, block));
        assert!(!growth_fits(f, placed + 1, grown, block));
        assert!(!growth_fits(f, placed, grown + 1, block));
        assert!(growth_fits(f, 0, grown + 1, block));
        assert!(!growth_fits(f, u64::MAX, grown, block));
    }

    #[test]
    fn an_eight_gb_card_keeps_room_for_the_upscaler_and_frame_generation() {
        let plain = placement_cap(EIGHT_GB_BUDGET, false);
        let upscaled = placement_cap(EIGHT_GB_BUDGET, true);
        assert_eq!(plain, EIGHT_GB_BUDGET / 10 * 8, "with neither on, as before");
        assert_eq!(plain - upscaled, UPSCALER_ROOM);
        let f = Figures { budget: EIGHT_GB_BUDGET, system: EIGHT_GB_BUDGET, used: 4 * GIB };
        assert_eq!(placement_room_since(f, 0, true), upscaled - 4 * GIB);
        assert_eq!(placement_room_since(f, 0, false), plain - 4 * GIB);
        // A placement that fits under four fifths but eats the upscaler's room is refused.
        let f = Figures { used: upscaled, ..f };
        assert_eq!(placement_room_since(f, 0, true), 0);
        assert!(placement_room_since(f, 0, false) >= UPSCALER_ROOM);
    }

    #[test]
    fn cards_with_room_place_as_before_with_the_upscaler_on() {
        for budget in [SHARE_UNDER, 15 * GIB, 16 * GIB, 22 * GIB, 24 * GIB] {
            assert_eq!(placement_cap(budget, true), budget / 10 * 8, "budget {} MB", budget >> 20);
            assert_eq!(placement_cap(budget, false), budget / 10 * 8);
        }
    }

    #[test]
    fn the_target_is_unchanged_by_the_upscaler_room() {
        // (LarpCity PR #5691: the margin is a thirty-second now.)
        let f = Figures { budget: EIGHT_GB_BUDGET, system: EIGHT_GB_BUDGET, used: 0 };
        assert_eq!(f.target(), EIGHT_GB_BUDGET - EIGHT_GB_BUDGET / 32);
    }

    // LarpCity PR #5691: the streaming pressure.
    const PRESSED: Sample = Sample { refused: 1000, pool_milli: 1000, card_over: false, card_past_budget: false };
    const CALM: Sample = Sample { refused: 0, pool_milli: 700, card_over: false, card_past_budget: false };

    fn run(p: &mut Pressure, s: Sample, frames: u32) -> Vec<u32> {
        (0..frames).filter_map(|_| p.step(s)).collect()
    }

    #[test]
    fn far_bands_are_thinned_first_and_the_nearest_last() {
        for level in 0..=MOST_PRESSURE {
            for band in 0..3 {
                assert!(adaptive_drop(level, band) >= adaptive_drop(level, band + 1), "level {level} band {band}");
            }
            if level < MOST_PRESSURE {
                for band in 0..=3 {
                    assert!(adaptive_drop(level, band) <= adaptive_drop(level + 1, band));
                }
            }
        }
        assert_eq!((0..=3).map(|b| adaptive_drop(0, b)).collect::<Vec<_>>(), [0, 0, 0, 0]);
        assert_eq!((0..=3).map(|b| adaptive_drop(1, b)).collect::<Vec<_>>(), [1, 1, 0, 0]);
        assert_eq!((0..=3).map(|b| adaptive_drop(MOST_PRESSURE, b)).collect::<Vec<_>>(), [2, 2, 2, 2]);
    }

    #[test]
    fn a_card_with_room_is_never_thinned() {
        let mut p = Pressure::default();
        assert!(run(&mut p, CALM, 10_000).is_empty());
        assert!(run(&mut p, Sample { refused: 0, pool_milli: 950, card_over: false, card_past_budget: false }, 10_000).is_empty());
        assert_eq!(p.level, 0);
    }

    #[test]
    fn refusals_raise_fast_and_calm_lowers_slowly() {
        let mut p = Pressure::default();
        assert_eq!(run(&mut p, PRESSED, RAISE_FRAMES * MOST_PRESSURE), [1, 2, 3, 4]);
        // Held at the most.
        assert!(run(&mut p, PRESSED, 1000).is_empty());
        // A full pool that takes what it asks for holds the level.
        assert!(run(&mut p, Sample { refused: 0, pool_milli: 990, card_over: false, card_past_budget: false }, 10_000).is_empty());
        assert_eq!(run(&mut p, CALM, LOWER_FRAMES - 1), Vec::<u32>::new());
        assert_eq!(run(&mut p, CALM, 1), [3]);
        // The card past its target presses as refusals do.
        let mut q = Pressure::default();
        assert_eq!(run(&mut q, Sample { refused: 0, pool_milli: 500, card_over: true, card_past_budget: false }, RAISE_FRAMES), [1]);
    }

    #[test]
    fn a_paging_stall_sheds_only_with_the_switch_on_and_the_card_at_its_target() {
        let card = |used: u64| Some(Figures { budget: 8 << 30, system: 8 << 30, used });
        let target = card(0).unwrap().target();
        assert!(sheds_for_stall(true, true, card(target)));
        assert!(sheds_for_stall(true, true, card(8 << 30)));
        assert!(!sheds_for_stall(true, true, card(target - 1)), "a card with room");
        assert!(!sheds_for_stall(true, false, card(8 << 30)), "LARP_PAGING_SHED=0");
        assert!(!sheds_for_stall(false, true, card(8 << 30)), "no new stall");
        assert!(!sheds_for_stall(true, true, None), "no figures");
    }

    #[test]
    fn a_paging_stall_raises_the_pressure_at_once() {
        const STALLED: Sample = Sample { refused: 0, pool_milli: 500, card_over: true, card_past_budget: true };
        let mut p = Pressure::default();
        p.paging_stalled();
        assert_eq!(run(&mut p, STALLED, 1), [1], "the first frame after the stall, not the eighth");
        for level in 2..=CARD_PAST_BUDGET_MOST {
            p.paging_stalled();
            assert_eq!(run(&mut p, STALLED, 1), [level]);
        }
        p.paging_stalled();
        assert!(run(&mut p, STALLED, 1).is_empty(), "held at CARD_PAST_BUDGET_MOST without refusals");
    }

    #[test]
    fn a_small_cards_target_leaves_a_thirty_second_of_its_budget() {
        let f = |budget: u64| Figures { budget, system: budget, used: 0 };
        // A 6 GB laptop's budget: 5226 MB, the target 163 MB under it.
        assert_eq!(f(5226 << 20).target() >> 20, 5226 - 5226 / 32 - 1);
        // A small budget keeps the least margin.
        assert_eq!(f(4096 << 20).target(), (4096 - 160) << 20);
        // A large one a thirty-second.
        assert_eq!(f(16 << 30).target(), (16 << 30) - (512 << 20));
    }

    #[test]
    fn the_card_past_its_target_thins_far_bands_only_and_holds() {
        const OVER: Sample = Sample { refused: 0, pool_milli: 500, card_over: true, card_past_budget: false };
        let mut p = Pressure::default();
        // Raised to the card's most and held there, however long.
        assert_eq!(run(&mut p, OVER, 100_000), (1..=CARD_OVER_MOST).collect::<Vec<_>>());
        // Refusals raise past it; the card past its target alone then
        // lowers back to its most, not below.
        let hot = Sample { refused: 5, pool_milli: 1000, card_over: true, card_past_budget: false };
        assert_eq!(run(&mut p, hot, RAISE_FRAMES * 2), [3, 4]);
        let levels = run(&mut p, OVER, 1_000_000);
        assert_eq!(levels.last(), Some(&CARD_OVER_MOST));
        assert!(levels.iter().all(|&l| l >= CARD_OVER_MOST));
    }

    #[test]
    fn over_budget_steps_to_three_without_touching_nearest() {
        const PAST_BUDGET: Sample = Sample { refused: 0, pool_milli: 500, card_over: true, card_past_budget: true };
        let mut p = Pressure::default();
        assert_eq!(run(&mut p, PAST_BUDGET, 10_000), [1, 2, 3]);
        assert_eq!(adaptive_drop(3, 3), 1);
    }

    #[test]
    fn a_lowering_undone_soon_after_asks_for_a_longer_calm() {
        let mut p = Pressure::default();
        run(&mut p, PRESSED, RAISE_FRAMES * 2);
        assert_eq!(p.level, 2);
        assert_eq!(run(&mut p, CALM, LOWER_FRAMES), [1]);
        // Pressed again at once: a bounce.
        assert_eq!(run(&mut p, PRESSED, RAISE_FRAMES), [2]);
        assert_eq!(p.bounces, 1);
        assert!(run(&mut p, CALM, LOWER_FRAMES * 2 - 1).is_empty());
        assert_eq!(run(&mut p, CALM, 1), [1]);
        // Bounces are bounded.
        for _ in 0..10 {
            run(&mut p, PRESSED, RAISE_FRAMES);
            run(&mut p, CALM, LOWER_FRAMES << MOST_BOUNCES);
        }
        assert!(p.bounces <= MOST_BOUNCES);
    }

    #[test]
    fn refusal_report_trigger_respects_transitions_summaries_and_cooldown() {
        assert!(super::should_emit_refusal_report(10, 10, true, 0, 0));
        assert!(super::should_emit_refusal_report(900, 800, false, 1, 0));
        assert!(super::should_emit_refusal_report(900, 800, false, 0, 2));
        assert!(!super::should_emit_refusal_report(900, 800, false, 0, 0));
        assert!(!super::should_emit_refusal_report(200, 100, false, 50, 0));
        assert!(super::should_emit_refusal_report(250, 100, false, 50, 0));
    }
}
