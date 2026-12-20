//! `LARP_HEAP_DIRECT=1` (opt-in, default off; LarpCity #5707, after Nipeno's
//! `RicerBoy/DropItLikeItsHot#289` design): the fed heap's card buffer in
//! card memory the CPU maps (GPU_UPLOAD, `Shadow::fed_copy`), and an
//! announcement written into it in place where that is as safe as the
//! queued copy it replaces.
//!
//! The queued copy (`Feed::queue`) puts the bytes up on the copy queue just
//! ahead of the next submission, and every submission waits for the copy
//! queue (`Host::behind_copies`): much of the graphics queue's idle a frame
//! is that wait. Written in place, the bytes need no copy and no wait.
//!
//! The cut. A queued copy goes with the first host submission that takes
//! the feed's copies after it was queued (`heapfeed::send`, inside
//! `Host::submit`, under the submission lock). Since submit-ahead the
//! title's `ExecuteCommandLists` usually returns before that: its calls wait
//! in submit-ahead's line or on a queue held at a wait for a memory value,
//! and `Host::submit` runs later on the submit thread. So the moment that
//! decides which submission sees a queued copy is the host submission's cut,
//! not the title's call. Writes in place are numbered by the same moment:
//! [`cut_locked`] is called in every `Host::submit` right after its last
//! take of the feed's copies, under the feed's lock, and it waits for the
//! bytes of every write in place decided before it. A write in place decided
//! before submission `n`'s cut is seen by `n` whole, exactly as a copy queued
//! then would be.
//!
//! Per [`SPAN`]-byte stripe of the heap, two marks, each a host submission
//! number:
//! - `COPY`: the submission whose cut took the newest queued copy into the
//!   stripe, or [`PENDING`] while that copy waits for a cut. Its copy has run
//!   once that submission has finished (`crate::host::finished`). Until then
//!   a write in place could be overwritten by that older copy, so the stripe
//!   is queued.
//! - `DIRECT`: the first submission that can see the stripe's newest write
//!   in place: the one after the newest cut when the write was decided. While
//!   that submission is cut and not finished, a write in place could change
//!   bytes it reads, so the stripe is queued instead, as today: its copy goes
//!   with the next cut.
//!
//! A later list can still read a stripe after the first consumer finishes.
//! Until all uses of aliased views can be tracked, only write in place
//! between completed submissions. The submitter joins earlier writers
//! before it issues any GPU work, including early uploads.
//!
//! Title submissions waiting in submit-ahead's line (or held at a memory
//! wait) are not counted as in flight, on purpose: none of them is cut yet,
//! so a write in place before their cut reaches each of them whole, and the
//! queued copy that would replace it would be taken by the very same cut and
//! reach the same submission.
//!
//! Needs GPU upload heaps: Windows 11 24H2 or later with a large BAR (on
//! older releases the runtime has none, and the heap is fed through the copy
//! queue whatever the switch says).
//!
//! Local adaptation: announcements travel the single-lock feed path while in
//! use (never the shard path), so every queue, mark and cut meets under the
//! feed's lock exactly as above. The write-combining drain after bytes land
//! uses an `SFENCE` on x86-64 (cheaper than a full `SeqCst` fence); other
//! architectures keep the `SeqCst` fence.

use std::sync::OnceLock;
use std::sync::atomic::{
    AtomicU64, AtomicUsize,
    Ordering::{AcqRel, Acquire, Relaxed, Release},
};

/// Bytes of a tracking stripe in [`Marks`]: 512 B (128x finer than 64 KiB;
/// ~5.4 MiB for a 174 MiB fed heap) so adjacent ~140 B constant/transient
/// ring allocations do not cause false-sharing `CopyPending` fallbacks.
const SPAN: usize = 512;

/// Bytes per lock bucket for [`STRIPE_LOCKS`] (`LARP_HEAP_DIRECT_FAST=1`).
const LOCK_SPAN: usize = 64 << 10;
const STRIPE_LOCK_COUNT: usize = 64;

#[repr(align(64))]
struct StripeLock(std::sync::Mutex<()>);

static STRIPE_LOCKS: [StripeLock; STRIPE_LOCK_COUNT] =
    [const { StripeLock(std::sync::Mutex::new(())) }; STRIPE_LOCK_COUNT];

/// Shared-read / exclusive-write gate synchronizing parallel fast-path direct
/// decisions with `cut_locked` when `LARP_HEAP_DIRECT_FAST=1`.
/// Lock order DAG: `CARDS_OWN.read()` / `FEED` -> `CUT_GATE` -> `STRIPE_LOCKS[0..63]` (ascending).
static CUT_GATE: std::sync::RwLock<()> = std::sync::RwLock::new(());
static DIRECT_BASE: AtomicUsize = AtomicUsize::new(0);

pub(super) struct StripeGuards {
    _guards: smallvec::SmallVec<[std::sync::MutexGuard<'static, ()>; 4]>,
}

#[inline]
pub(super) fn stripe_mask(from: usize, to: usize) -> u64 {
    if from >= to {
        return 0;
    }
    let first = from / LOCK_SPAN;
    let last = (to - 1) / LOCK_SPAN;
    if last - first + 1 >= STRIPE_LOCK_COUNT {
        return u64::MAX;
    }
    let mut mask = 0u64;
    for s in first..=last {
        mask |= 1u64 << (s & (STRIPE_LOCK_COUNT - 1));
    }
    mask
}

pub(super) fn lock_stripes(mut mask: u64) -> StripeGuards {
    let mut guards = smallvec::SmallVec::new();
    while mask != 0 {
        let bit = mask.trailing_zeros() as usize;
        mask &= mask - 1;
        guards.push(STRIPE_LOCKS[bit].0.lock().unwrap_or_else(|e| e.into_inner()));
    }
    StripeGuards { _guards: guards }
}

/// Opt-in parallel 64-way lock-striped ReBAR fast path (`LARP_HEAP_DIRECT_FAST=1`,
/// default off so baseline `LARP_HEAP_DIRECT=1` keeps Pass #6 `idle_for_write` safety).
pub(super) fn fast_wanted() -> bool {
    static FAST: OnceLock<bool> = OnceLock::new();
    *FAST.get_or_init(|| {
        std::env::var("LARP_HEAP_DIRECT_FAST").is_ok_and(|v| {
            let v = v.trim();
            v == "1" || v.eq_ignore_ascii_case("on") || v.eq_ignore_ascii_case("true")
        })
    })
}

/// `LARP_HEAP_DIRECT=1` (opt-in, default off): whether the fed heap is requested
/// in CPU-mapped card memory (`D3D12_HEAP_TYPE_GPU_UPLOAD`). Hosts without GPU
/// upload heaps fall back to the copy queue regardless. Read once.
pub(crate) fn wanted() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var("LARP_HEAP_DIRECT").is_ok_and(|v| {
            let v = v.trim();
            v == "1" || v.eq_ignore_ascii_case("on") || v.eq_ignore_ascii_case("true")
        })
    })
}

/// Whether the fed heap may be made in CPU-mapped card memory: requires
/// D3D12 GPU upload heap support (`D3D12_FEATURE_D3D12_OPTIONS16::GPUUploadHeapSupported`).
pub(crate) fn mapped_heap_allowed(upload_heaps: bool) -> bool {
    upload_heaps
}

/// A stripe's `COPY` mark while its newest queued copy waits for a cut.
const PENDING: u64 = u64::MAX;

/// Whether a write in place is safe for a stripe whose marks are `copy` and
/// `direct`, with submissions up to `cut` cut and up to `finished` done.
pub(crate) fn may_write(copy: u64, direct: u64, finished: u64, cut: u64) -> bool {
    let copy_landed = copy <= finished;
    let seen_in_flight = direct > finished && direct <= cut;
    copy_landed && !seen_in_flight
}

/// Why a range may not be written in place ([`Marks::check`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict {
    InPlace,
    /// A queued copy into a stripe has not run (or not been cut).
    CopyPending,
    /// A submission in flight is the first to see a stripe's newest write in place.
    InFlight,
}

/// The two marks of every stripe of the heap.
struct Marks {
    copy: Box<[AtomicU64]>,
    direct: Box<[AtomicU64]>,
}

fn stripes_of(from: usize, to: usize) -> std::ops::RangeInclusive<usize> {
    from / SPAN..=(to - 1) / SPAN
}

impl Marks {
    /// For a heap of `heap_len` bytes whose first fill is queued: every
    /// stripe waits for its cut.
    fn new(heap_len: usize) -> Marks {
        let stripes = heap_len.div_ceil(SPAN);
        Marks {
            copy: (0..stripes).map(|_| AtomicU64::new(PENDING)).collect(),
            direct: (0..stripes).map(|_| AtomicU64::new(0)).collect(),
        }
    }

    /// Heap offsets `[from, to)` (`from < to`) against submissions cut up to
    /// `cut` and finished up to `finished`.
    fn check(&self, from: usize, to: usize, finished: u64, cut: u64) -> Verdict {
        let mut verdict = Verdict::InPlace;
        for s in stripes_of(from, to) {
            let (Some(c), Some(d)) = (self.copy.get(s), self.direct.get(s)) else { return Verdict::CopyPending };
            let (c, d) = (c.load(Acquire), d.load(Acquire));
            if !may_write(c, d, finished, cut) {
                if c > finished {
                    return Verdict::CopyPending;
                }
                verdict = Verdict::InFlight;
            }
        }
        verdict
    }

    /// `[from, to)` written in place with submissions up to `cut` cut: the
    /// next one is the first to see it.
    fn wrote(&self, from: usize, to: usize, cut: u64) {
        for s in stripes_of(from, to) {
            if let Some(d) = self.direct.get(s) {
                d.fetch_max(cut + 1, Release);
            }
        }
    }

    /// `[from, to)` queued for a copy: pending until a cut takes it.
    fn queued(&self, from: usize, to: usize) {
        for s in stripes_of(from, to) {
            if let Some(c) = self.copy.get(s) {
                c.store(PENDING, Release);
            }
        }
    }

    /// Submission `number`'s cut took the queued copies into `[at, at + len)`
    /// of `ranges`: every copy queued so far (a take empties the feed's list, all
    /// under its lock), so each stripe's newest copy is among them.
    fn sent(&self, ranges: impl Iterator<Item = (u64, u64)>, number: u64) {
        for (at, len) in ranges.filter(|&(_, len)| len > 0) {
            for s in stripes_of(at as usize, (at + len) as usize) {
                if let Some(c) = self.copy.get(s) {
                    c.store(number, Release);
                }
            }
        }
    }
}

static MARKS: OnceLock<Marks> = OnceLock::new();

/// The newest host submission past its cut ([`cut_locked`]). Set under the
/// feed's lock.
static CUT: AtomicU64 = AtomicU64::new(0);

/// The newest host submission whose lists were handed to the card
/// ([`executed`], fired from `Host::submit` right after `send_groups` /
/// `send_lists`, on every path past the cut via a guard). P0 (#5707): a
/// write in place decided while `CUT > EXECUTED` would be stamped
/// `CUT + 1` ("first seen by N+1") yet land in card memory ahead of
/// submission N's GPU reads, tearing across them; while the window is open
/// every write falls back to its queued copy instead.
static EXECUTED: AtomicU64 = AtomicU64::new(0);

/// Serializes the card-buffer memcpys of writes decided in place, in
/// announcement order. P1 (#5707): concurrent `written` calls otherwise race
/// each other's write-combining stores over overlapping ranges. Taken while
/// the feed's lock is still held (so memcpy order matches decision order)
/// and released after the bytes land and drain; never the reverse order
/// (the feed's lock is never acquired while this is held).
static WRITE_ORDER: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Raised at each cut, under the feed's lock; writes in place decided under
/// it are counted in [`WRITING`] by its parity until their bytes are written.
static EPOCH: AtomicU64 = AtomicU64::new(0);
static WRITING: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

/// Writes in place and bytes; announcements queued instead because of a
/// mark (copy pending, submission in flight) and bytes; since the last line.
static COUNTS: [AtomicU64; 6] = [const { AtomicU64::new(0) }; 6];

/// Whether writes in place are in use (the heap is in card memory the CPU
/// maps and was filled): one load.
pub(super) fn in_use() -> bool {
    MARKS.get().is_some()
}

#[inline]
pub(super) fn base() -> usize {
    DIRECT_BASE.load(Acquire)
}

/// The heap's `heap_len` bytes went up whole by a queued copy (the first
/// fill): every stripe waits for its cut. Publishes `direct_base` only when
/// `LARP_HEAP_DIRECT_FAST=1` is opted in.
pub(super) fn start(heap_len: usize, direct_base: usize) {
    let _ = MARKS.set(Marks::new(heap_len));
    if fast_wanted() {
        DIRECT_BASE.store(direct_base, Release);
    }
}

pub(super) fn try_begin_fast(pieces: &[(usize, usize)], start: usize) -> Option<(StripeGuards, u64)> {
    let m = MARKS.get()?;
    let mut mask = 0u64;
    for &(a, b) in pieces {
        mask |= stripe_mask(a - start, b - start);
    }
    if mask == 0 {
        return None;
    }
    let cut_guard = CUT_GATE.read().unwrap_or_else(|e| e.into_inner());
    let finished = crate::host::finished();
    let cut = CUT.load(Acquire);
    // Until all uses of aliased views across later submissions are tracked,
    // never overwrite a stripe while submissions are in flight (module header).
    if !idle(crate::host::started(), finished, cut, EXECUTED.load(Acquire)) {
        return None;
    }
    let guards = lock_stripes(mask);
    let finished = crate::host::finished();
    let cut = CUT.load(Acquire);
    if !idle(crate::host::started(), finished, cut, EXECUTED.load(Acquire)) {
        return None;
    }
    for &(a, b) in pieces {
        if m.check(a - start, b - start, finished, cut) != Verdict::InPlace {
            return None;
        }
    }
    let mut total_bytes = 0u64;
    for &(a, b) in pieces {
        m.wrote(a - start, b - start, cut);
        total_bytes += (b - a) as u64;
    }
    if crate::ride::transfers() {
        crate::ride::add(crate::ride::Metric::DirectWrites, pieces.len() as u64);
        crate::ride::add(crate::ride::Metric::DirectBytes, total_bytes);
    }
    COUNTS[0].fetch_add(pieces.len() as u64, Relaxed);
    COUNTS[1].fetch_add(total_bytes, Relaxed);
    let epoch = writing(pieces.len());
    drop(cut_guard);
    Some((guards, epoch))
}

pub(super) fn try_begin_slow(from: usize, to: usize) -> Option<(StripeGuards, u64)> {
    let m = MARKS.get()?;
    let cut_guard = CUT_GATE.read().unwrap_or_else(|e| e.into_inner());
    let bytes = (to - from) as u64;
    if !idle(crate::host::started(), crate::host::finished(), CUT.load(Acquire), EXECUTED.load(Acquire)) {
        COUNTS[4].fetch_add(1, Relaxed);
        COUNTS[5].fetch_add(bytes, Relaxed);
        return None;
    }
    let guards = lock_stripes(stripe_mask(from, to));
    let finished = crate::host::finished();
    let cut = CUT.load(Acquire);
    if !idle(crate::host::started(), finished, cut, EXECUTED.load(Acquire)) {
        COUNTS[4].fetch_add(1, Relaxed);
        COUNTS[5].fetch_add(bytes, Relaxed);
        return None;
    }
    let verdict = m.check(from, to, finished, cut);
    match verdict {
        Verdict::InPlace => {
            m.wrote(from, to, cut);
            if crate::ride::transfers() {
                crate::ride::add(crate::ride::Metric::DirectWrites, 1);
                crate::ride::add(crate::ride::Metric::DirectBytes, bytes);
            }
            COUNTS[0].fetch_add(1, Relaxed);
            COUNTS[1].fetch_add(bytes, Relaxed);
            let epoch = writing(1);
            drop(cut_guard);
            Some((guards, epoch))
        }
        Verdict::CopyPending => {
            if crate::ride::transfers() {
                crate::ride::add(crate::ride::Metric::DirectPending, 1);
            }
            COUNTS[2].fetch_add(1, Relaxed);
            COUNTS[3].fetch_add(bytes, Relaxed);
            None
        }
        Verdict::InFlight => {
            if crate::ride::transfers() {
                crate::ride::add(crate::ride::Metric::DirectBusy, 1);
            }
            COUNTS[4].fetch_add(1, Relaxed);
            COUNTS[5].fetch_add(bytes, Relaxed);
            None
        }
    }
}

/// Whether a cut submission has not been handed to the card yet (P0,
/// #5707): writes in place must fall back to their queued copies meanwhile.
pub(super) fn post_cut() -> bool {
    CUT.load(Acquire) != EXECUTED.load(Acquire)
}

fn idle(started: u64, finished: u64, cut: u64, executed: u64) -> bool {
    started == finished && cut == executed && cut <= finished
}

/// Under the feed lock. Do not stall the CPU waiting for GPU progress.
pub(super) fn idle_for_write(bytes: usize) -> bool {
    let finished = crate::host::finished();
    if idle(crate::host::started(), finished, CUT.load(Acquire), EXECUTED.load(Acquire)) {
        return true;
    }
    COUNTS[4].fetch_add(1, Relaxed);
    COUNTS[5].fetch_add(bytes as u64, Relaxed);
    if crate::ride::transfers() {
        crate::ride::add(crate::ride::Metric::DirectBusy, 1);
    }
    false
}

/// Heap offsets `[from, to)` (`from < to`): whether they may be written in
/// place now. Under the feed's lock. Counted.
pub(super) fn may(from: usize, to: usize) -> bool {
    let Some(m) = MARKS.get() else { return false };
    // P0: decided after a cut but before its execute, a write stamped
    // `CUT + 1` would land ahead of that submission's GPU reads.
    if post_cut() {
        COUNTS[4].fetch_add(1, Relaxed);
        COUNTS[5].fetch_add((to - from) as u64, Relaxed);
        return false;
    }
    let verdict = m.check(from, to, crate::host::finished(), CUT.load(Relaxed));
    let bytes = (to - from) as u64;
    if verdict == Verdict::CopyPending && crate::ride::transfers() {
        crate::ride::add(crate::ride::Metric::DirectPending, 1);
    }
    match verdict {
        Verdict::InPlace => {}
        Verdict::CopyPending => {
            COUNTS[2].fetch_add(1, Relaxed);
            COUNTS[3].fetch_add(bytes, Relaxed);
        }
        Verdict::InFlight => {
            COUNTS[4].fetch_add(1, Relaxed);
            COUNTS[5].fetch_add(bytes, Relaxed);
        }
    }
    verdict == Verdict::InPlace
}

/// Heap offsets `[from, to)` are to be written in place: marked, under the
/// feed's lock.
pub(super) fn wrote(from: usize, to: usize) {
    if crate::ride::transfers() {
        crate::ride::add(crate::ride::Metric::DirectWrites, 1);
        crate::ride::add(crate::ride::Metric::DirectBytes, (to - from) as u64);
    }
    COUNTS[0].fetch_add(1, Relaxed);
    COUNTS[1].fetch_add((to - from) as u64, Relaxed);
    if let Some(m) = MARKS.get() {
        m.wrote(from, to, CUT.load(Relaxed));
    }
}

/// Heap offsets `[from, to)` were queued for a copy. Under the feed's lock.
pub(super) fn queued(from: usize, to: usize) {
    if let Some(m) = MARKS.get() {
        let _guards = fast_wanted().then(|| lock_stripes(stripe_mask(from, to)));
        m.queued(from, to);
    }
}

/// Submission `number`'s take of the queued copies (heap-relative offsets).
/// Under the feed's lock.
pub(super) fn sent(ranges: impl Iterator<Item = (u64, u64)>, number: u64) {
    if let Some(m) = MARKS.get() {
        m.sent(ranges, number);
    }
}

/// `n` writes in place decided under the feed's lock (held): counted until
/// their bytes are written ([`written`]); the epoch to give it.
pub(super) fn writing(n: usize) -> u64 {
    let epoch = EPOCH.load(Acquire);
    WRITING[(epoch & 1) as usize].fetch_add(n as u64, Release);
    epoch
}

/// The `n` writes of `epoch` ([`writing`]) have their bytes in the card
/// buffer. The fence drains the processor's write-combining buffers first:
/// an `SFENCE` on x86-64 (cheaper than a full `SeqCst` fence, and enough:
/// only the CPU's WC stores must land before the GPU is told), a `SeqCst`
/// fence elsewhere.
pub(super) fn written(epoch: u64, n: usize) {
    #[cfg(target_arch = "x86_64")]
    // SAFETY: `SFENCE` only orders the CPU's own stores; no memory is
    // touched.
    unsafe {
        std::arch::x86_64::_mm_sfence()
    };
    #[cfg(not(target_arch = "x86_64"))]
    std::sync::atomic::fence(std::sync::atomic::Ordering::SeqCst);
    WRITING[(epoch & 1) as usize].fetch_sub(n as u64, Release);
}

/// Submission `number` is past its last take of the feed's copies, under the
/// feed's lock (held when the heap is written in place; with buffer objects'
/// writes in place alone, not needed: theirs are decided under their own
/// lock and written inside the close's call): from here on a write in place
/// is first seen by the next one. The epoch whose writes the cut waits for
/// ([`wait_written`]).
pub(super) fn cut_locked(number: u64) -> u64 {
    let _cut = fast_wanted().then(|| CUT_GATE.write().unwrap_or_else(|e| e.into_inner()));
    CUT.fetch_max(number, Release);
    EPOCH.fetch_add(1, AcqRel)
}

/// The newest host submission past its cut ([`cut_locked`]).
pub(super) fn cut_now() -> u64 {
    CUT.load(Acquire)
}

/// Submission `number`'s lists were handed to the card: from here on a write
/// decided in place is first seen by a later submission, so the post-cut
/// window closes. Fired on every path past the cut (a guard in
/// `Host::submit`); `fetch_max` so a stale fire can never move it back.
pub(super) fn executed(number: u64) {
    EXECUTED.fetch_max(number, Release);
}

/// The cut's second epoch bump, for object-direct closes: call while holding
/// `OWNED_SENDS` (`crate::shadow`), after [`cut_locked`]. Closes enter their
/// write epoch under that same lock, so one is either counted in an epoch
/// the cut waits for or enters the next one (decided after the cut, hence
/// covered by the [`post_cut`] gate). Returns the waited epoch.
pub(super) fn bump_epoch_locked() -> u64 {
    EPOCH.fetch_add(1, AcqRel)
}

/// The card-buffer memcpy order of writes decided in place (P1, #5707):
/// take while the feed's lock is still held, hold across the bytes landing
/// and draining. Never acquire the feed's lock while this is held.
pub(super) fn write_order() -> std::sync::MutexGuard<'static, ()> {
    WRITE_ORDER.lock().unwrap_or_else(|e| e.into_inner())
}

/// Waits until the writes in place of `epoch` (decided before its cut) have
/// their bytes in the card buffer: a short spin, then yields, then 1 ms sleep
/// backoff to avoid Windows priority-inversion starvation. The feed's lock is
/// not held.
pub(super) fn wait_written(epoch: u64) {
    let writing = &WRITING[(epoch & 1) as usize];
    for _ in 0..2_000 {
        if writing.load(Acquire) == 0 {
            return;
        }
        std::hint::spin_loop();
    }
    let mut yields = 0u32;
    while writing.load(Acquire) != 0 {
        if yields < 256 {
            yields += 1;
            std::thread::yield_now();
        } else {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }
}

/// The meter's line (`heapfeed::line`), when in use.
pub(super) fn line(frames: f64) {
    let c: [u64; 6] = std::array::from_fn(|i| COUNTS[i].swap(0, Relaxed));
    if MARKS.get().is_none() {
        return;
    }
    let all = c[0] + c[2] + c[4];
    tracing::info!(
        "the fed graphics heap written in place (LARP_HEAP_DIRECT=1) per frame: {:.0} ranges ({:.2} MB); \
         queued instead, a copy into the stripe still pending {:.1} ({:.3} MB), \
         heap busy {:.1} ({:.3} MB); {:.2} % in place",
        c[0] as f64 / frames,
        c[1] as f64 / 1e6 / frames,
        c[2] as f64 / frames,
        c[3] as f64 / 1e6 / frames,
        c[4] as f64 / frames,
        c[5] as f64 / 1e6 / frames,
        if all == 0 { 0.0 } else { 100.0 * c[0] as f64 / all as f64 },
    );
}

#[cfg(test)]
mod tests {
    use super::{Marks, PENDING, SPAN, Verdict, mapped_heap_allowed, may_write};

    #[test]
    fn direct_writes_wait_for_later_alias_readers_and_early_submits() {
        assert!(super::idle(5, 5, 5, 5));
        // A subsequent list need not have announced a write to this stripe.
        assert!(may_write(3, 4, 5, 6));
        assert!(!super::idle(6, 5, 6, 6));
        assert!(!super::idle(6, 5, 5, 5));
        assert!(!super::idle(6, 6, 6, 5));
        assert!(super::idle(6, 6, 6, 6));
    }

    #[test]
    fn merged_copy_extension_holds_both_stripes_until_landed() {
        let marks = Marks::new(2 * SPAN);
        marks.sent([(0, (2 * SPAN) as u64)].into_iter(), 1);
        marks.queued(SPAN - 16, SPAN);
        marks.queued(SPAN, SPAN + 16);
        for at in [SPAN - 1, SPAN] {
            assert_eq!(marks.check(at, at + 1, 1, 1), Verdict::CopyPending);
        }
        marks.sent([((SPAN - 16) as u64, 32)].into_iter(), 2);
        assert_eq!(marks.check(0, 2 * SPAN, 1, 2), Verdict::CopyPending);
        assert_eq!(marks.check(0, 2 * SPAN, 2, 2), Verdict::InPlace);
    }

    #[test]
    fn a_pending_copy_keeps_the_stripe_queued() {
        // Copy cut by submission 10; 9 finished: not yet run.
        assert!(!may_write(10, 0, 9, 9));
        assert!(!may_write(10, 0, 9, 12));
        // 10 finished: the copy has run.
        assert!(may_write(10, 0, 10, 12));
        // Not cut yet: never landed, whatever has finished.
        assert!(!may_write(PENDING, 0, u64::MAX - 1, u64::MAX - 1));
    }

    #[test]
    fn a_submission_in_flight_that_sees_the_stripe_keeps_it_queued() {
        // Written in place for submission 7, which is cut (7) and not finished (6).
        assert!(!may_write(0, 7, 6, 7));
        // Not yet cut (waiting in submit-ahead's line, say): more writes for it are fine.
        assert!(may_write(0, 7, 6, 6));
        // Finished: fine.
        assert!(may_write(0, 7, 7, 9));
    }

    #[test]
    fn untouched_stripes_are_written_in_place() {
        assert!(may_write(0, 0, 0, 0));
        assert!(may_write(3, 2, 5, 8));
    }

    #[test]
    fn stripe_mask_and_lock_stripes_allow_disjoint_and_serialize_overlap() {
        use std::sync::Barrier;
        use std::sync::atomic::{AtomicUsize, Ordering::AcqRel};
        assert_eq!(super::stripe_mask(0, 0), 0);
        assert_eq!(super::stripe_mask(0, 1), 1u64 << 0);
        assert_eq!(
            super::stripe_mask(super::LOCK_SPAN - 4, super::LOCK_SPAN + 4),
            (1u64 << 0) | (1u64 << 1)
        );
        assert_eq!(super::stripe_mask(0, 64 * super::LOCK_SPAN), u64::MAX);

        let barrier = Barrier::new(2);
        std::thread::scope(|s| {
            let t0 = s.spawn(|| {
                let _g = super::lock_stripes(super::stripe_mask(0, 64));
                barrier.wait();
            });
            let t1 = s.spawn(|| {
                let _g = super::lock_stripes(super::stripe_mask(super::LOCK_SPAN, super::LOCK_SPAN + 64));
                barrier.wait();
            });
            t0.join().unwrap();
            t1.join().unwrap();
        });

        let active = AtomicUsize::new(0);
        let mask_a = super::stripe_mask(0, 2 * super::LOCK_SPAN);
        let mask_b = super::stripe_mask(super::LOCK_SPAN, 3 * super::LOCK_SPAN);
        std::thread::scope(|s| {
            for mask in [mask_a, mask_b] {
                let active = &active;
                s.spawn(move || {
                    for _ in 0..200 {
                        let _g = super::lock_stripes(mask);
                        assert_eq!(active.fetch_add(1, AcqRel), 0);
                        std::thread::yield_now();
                        assert_eq!(active.fetch_sub(1, AcqRel), 1);
                    }
                });
            }
        });
    }

    #[test]
    fn fine_512b_stripes_isolate_adjacent_allocations_and_queued_blocks_overlap() {
        assert_eq!(SPAN, 512);
        let m = Marks::new(4 * SPAN);
        m.sent([(0, (4 * SPAN) as u64)].into_iter(), 1);
        m.wrote(0, 140, 1);
        assert_eq!(m.check(0, 140, 1, 2), Verdict::InFlight);
        assert_eq!(m.check(512, 512 + 140, 1, 2), Verdict::InPlace);
        m.queued(512, 512 + 140);
        assert_eq!(m.check(512, 512 + 140, 2, 2), Verdict::CopyPending);
        assert_eq!(m.check(1024, 1024 + 140, 2, 2), Verdict::InPlace);
        m.sent([(512, 140)].into_iter(), 3);
        assert_eq!(m.check(512, 512 + 140, 2, 3), Verdict::CopyPending);
        assert_eq!(m.check(512, 512 + 140, 3, 3), Verdict::InPlace);
    }

    #[test]
    fn a_copy_not_cut_yet_holds_past_finished_submissions() {
        let m = Marks::new(4 * SPAN);
        m.sent([(0, 4 * SPAN as u64)].into_iter(), 10);
        m.queued(SPAN + 5, SPAN + 9);
        assert_eq!(m.check(SPAN, SPAN + 16, 11, 11), Verdict::CopyPending);
        assert_eq!(m.check(0, 16, 11, 11), Verdict::InPlace);
        m.sent([((SPAN + 5) as u64, 4)].into_iter(), 12);
        assert_eq!(m.check(SPAN, SPAN + 16, 11, 12), Verdict::CopyPending);
        assert_eq!(m.check(SPAN, SPAN + 16, 12, 12), Verdict::InPlace);
        // A range over two stripes is held by either.
        assert_eq!(m.check(SPAN - 4, SPAN + 4, 11, 12), Verdict::CopyPending);
    }

    #[test]
    fn the_first_fill_holds_every_stripe_until_it_has_run() {
        let m = Marks::new(3 * SPAN + 1);
        assert_eq!(m.check(0, 1, 50, 50), Verdict::CopyPending);
        assert_eq!(m.check(3 * SPAN, 3 * SPAN + 1, 50, 50), Verdict::CopyPending);
        m.sent([(0, (3 * SPAN + 1) as u64)].into_iter(), 51);
        assert_eq!(m.check(0, 3 * SPAN + 1, 50, 51), Verdict::CopyPending);
        assert_eq!(m.check(0, 3 * SPAN + 1, 51, 51), Verdict::InPlace);
        // Past the heap: not in place.
        assert_eq!(m.check(4 * SPAN, 4 * SPAN + 1, 51, 51), Verdict::CopyPending);
    }

    #[test]
    fn a_write_in_place_holds_its_stripe_while_its_first_viewer_runs() {
        let m = Marks::new(2 * SPAN);
        m.sent([(0, 2 * SPAN as u64)].into_iter(), 1);
        // Written with submissions cut up to 7: 8 sees it first.
        m.wrote(10, 20, 7);
        // 8 not cut (its call waits in submit-ahead's line): still in place.
        assert_eq!(m.check(0, 30, 7, 7), Verdict::InPlace);
        // 8 cut and running: queued.
        assert_eq!(m.check(0, 30, 7, 8), Verdict::InFlight);
        // The other stripe is free.
        assert_eq!(m.check(SPAN, SPAN + 30, 7, 8), Verdict::InPlace);
        // 8 finished.
        assert_eq!(m.check(0, 30, 8, 9), Verdict::InPlace);
        // A copy queued meanwhile wins over the in-flight reason.
        m.wrote(10, 20, 9);
        m.queued(0, 4);
        assert_eq!(m.check(0, 30, 9, 10), Verdict::CopyPending);
    }

    #[test]
    fn the_first_viewer_is_the_queued_copys_submission_under_submit_ahead() {
        let m = Marks::new(SPAN);
        let mut x = 0x2545_F491_4F6C_DD1Du64;
        let (mut cut, mut calls) = (0u64, 0u64);
        let mut line: std::collections::VecDeque<u64> = std::collections::VecDeque::new();
        let mut waiting: Vec<(u64, Option<u64>)> = Vec::new();
        let mut seen_by_waiting_call = 0;
        for _ in 0..20_000 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            match x % 7 {
                0 | 1 => {
                    calls += 1;
                    line.push_back(calls);
                }
                2..=4 if !line.is_empty() || x.is_multiple_of(5) => {
                    let call = line.pop_front();
                    cut += 1;
                    for (marked, oldest) in waiting.drain(..) {
                        assert_eq!(marked, cut, "the queued copy would go with cut {cut}");
                        if oldest.is_some() {
                            assert_eq!(call, oldest, "a call made before the write gets its bytes");
                            seen_by_waiting_call += 1;
                        }
                    }
                }
                _ => {
                    m.wrote(0, 8, cut);
                    waiting.push((m.direct[0].load(std::sync::atomic::Ordering::Relaxed), line.front().copied()));
                }
            }
        }
        assert!(seen_by_waiting_call > 0);
    }

    #[test]
    fn no_upload_heaps_falls_back_to_the_copy_queue() {
        assert!(!mapped_heap_allowed(false));
        assert!(mapped_heap_allowed(true));
    }

    #[test]
    fn post_cut_window_and_epoch_wait() {
        use std::sync::atomic::Ordering::Relaxed;
        // P0: CUT past EXECUTED reads as post-cut until the execute fires.
        // (Kept in one test so no other test can interleave on the globals.)
        let cut = super::CUT.load(Relaxed).max(super::EXECUTED.load(Relaxed)) + 1;
        super::cut_locked(cut);
        assert!(super::post_cut(), "a cut without an execute must read as post-cut");
        super::executed(cut);
        assert!(!super::post_cut(), "the execute must close the window");
        // P2: the shared epoch carries an in-flight write past a cut: the
        // cut's waited epoch is the entered one, and its wait blocks until
        // the bytes land. (This is the exact pattern `objdirect::written`
        // and `heapfeed::cut` use.)
        let epoch = super::writing(1);
        let waited = super::cut_locked(super::CUT.load(Relaxed) + 1);
        assert_eq!(waited, epoch);
        std::thread::scope(|s| {
            let waiter = s.spawn(|| super::wait_written(waited));
            std::thread::sleep(std::time::Duration::from_millis(20));
            assert!(!waiter.is_finished(), "the cut must wait for the entered write's bytes");
            super::written(epoch, 1);
            waiter.join().unwrap();
        });
        // Leave no trace: close the second cut's window again.
        super::executed(super::CUT.load(Relaxed));
        assert!(!super::post_cut());
    }
}
