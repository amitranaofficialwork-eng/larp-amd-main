//! The title's view slots go back to its pool only when no list in flight
//! can name them, and their host slots keep what they showed until then.
//!
//! The title gives a view slot back with `desc_view_pool_free`, a lock-free
//! push onto a list that is last in, first out, with no frame count and no
//! fence: the slot freed last is the next one handed out.
//! Two of its paths free a slot
//! while frames in flight still pick it by the index in their data (a
//! material's parameter change, the mip record's release): lists recorded
//! before the free, and for the mip record's release lists of the frame
//! being recorded at the free, recorded after it, carry the index (the same
//! section). On the console that shows nothing: at most one frame is in
//! flight, and a slot handed out again names nothing until its texture's
//! reads are complete, then complete memory. Here the slot's next view is of
//! a host texture whose bytes are copied in at the next submission, and a
//! list sent before reads the texture's piece of the heap as it was left.
//!
//! So the push waits: [`defer`] (from the detour of `desc_view_pool_free`,
//! on the title's thread) queues the slot, and it is pushed ([`send`], and
//! at each later free) when [`FRAMES`] frames have begun since and every
//! submission started by then has finished. The frames counted are the
//! title's submit thread's (`crate::frame::current`: the frame-begin items it
//! has processed), not its render thread's, and a frame's lists are all
//! submitted once the submit thread begins the next frame. While the render
//! thread records frame M, the last frame whose lists can name the slot is
//! M, and the count is M-2 at least: the render thread waits for the present
//! before the last, no more.
//! Once it has recorded M, that last frame is M+1, which the update thread
//! builds then and whose draw data may name the slot, and the count is M-1
//! at least. Either way the count rises by three before every such list is
//! submitted. Until the
//! push no view can be written in the slot: the pool does not have it. The
//! layer's own state is as before: the detour tells it at the title's call
//! that the slot is freed (`crate::descriptor` `view_slot_freeing`,
//! `view_slot_freed`), and its record reads as no view from then
//! ([`defer`] clears the word the push will overwrite with the list's link;
//! no title code reads a freed slot's record).
//!
//! The same wait keeps the host slot: a slot freed while it showed a texture
//! of `crate::texevents`' registry keeps showing it while the slot waits here
//! (`crate::texevents::freed_held`), for the lists above, which may run up to
//! the push. Just before the push [`send`] ends that hold, and the host slot
//! is made from its record, null (`crate::texevents::slot_returning`): after
//! the push the pool may give the slot to a view on any thread at once, and
//! that view's making must find the hold over. So no record is ever written
//! in a slot whose hold stands, and one clock, this module's, ends both.
//!
//! The pool has no count of its own and `desc_view_pool_alloc` returns 0
//! from an empty list, untested by its callers. More than [`LIMIT`] slots
//! waiting is taken as a fault of this module's: the oldest are pushed
//! early, their holds ended first all the same, counted and said once.
//!
//! What the push calls is the title's function as it was, which is a
//! compare-and-exchange loop on the pool's globals and may run on any
//! thread.

mod pace;

use std::collections::VecDeque;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::{Acquire, Relaxed, Release}};
use std::time::Instant;

/// How deep the presents' queue is: the swap chain's buffers
/// (`LARP_SWAP_BUFFERS`, or Streamline's when it owns the swap chain), and
/// one more while frame generation holds a title picture back to generate
/// from (AMD's FSR swap chain, or the layer's own generation).
pub(crate) fn swap_buffers() -> u64 {
    let generating = crate::fsrfg::proxy() || crate::dlssfg::running().is_some();
    u64::from(crate::host::swap_buffers()) + u64::from(generating)
}

/// Frames the submit thread must have begun since a free before its stamp
/// is taken: one past the presents' queue, four at least (module comment).
fn frames_for(buffers: u64) -> u64 {
    buffers.max(3) + 1
}

/// Whether this thread may stamp: the submit-ahead worker counts as busy
/// until it returns, and its predecessors in the line have already run, so
/// it may even while more is queued; any other thread only while the line
/// is empty.
pub(crate) fn may_stamp() -> bool {
    stamp_allowed(crate::submitahead::busy(), crate::submitahead::on_worker)
}

fn stamp_allowed(busy: bool, on_worker: impl FnOnce() -> bool) -> bool {
    !busy || on_worker()
}

/// Slots waiting before a warning. The pool holds 327,680; a driven run
/// frees up to some 2,800 a frame.
const LIMIT: usize = 65_536;

struct Waiting {
    slot: u64,
    /// The frame of the free.
    frame: u64,
    /// The submission to wait for after the frames' wait; 0 until stamped.
    stamp: u64,
}

struct Queue {
    entries: VecDeque<Waiting>,
    /// Length of the stamped prefix `entries[0..stamped]` whose entries all
    /// have `stamp != 0`; every entry at `stamped..` still has `stamp == 0`.
    /// Advancing this cursor avoids rescanning thousands of already-stamped
    /// entries on every `defer` / `send`.
    stamped: usize,
    pace: pace::Budget,
}

impl Queue {
    const fn new() -> Self {
        Self {
            entries: VecDeque::new(),
            stamped: 0,
            pace: pace::Budget::new(),
        }
    }

    fn push(&mut self, slot: u64, frame: u64) {
        self.entries.push_back(Waiting { slot, frame, stamp: 0 });
    }

    #[cfg(test)]
    fn take_ready(&mut self, frame: u64, finished: u64) -> (Vec<u64>, u64) {
        self.take_stamped(frame, finished, usize::MAX)
    }

    /// Stamps the entries, from `self.stamped`, whose `wait` frames are
    /// over with the next submission. Only the ordered submission path can
    /// (`can_stamp`); oldest first, so frames and stamps rise along the
    /// queue.
    fn stamp(&mut self, frame: u64, started: u64, can_stamp: bool, wait: u64) {
        if !can_stamp {
            return;
        }
        while let Some(w) = self.entries.get_mut(self.stamped) {
            if frame < w.frame.saturating_add(wait) {
                break;
            }
            w.stamp = started.saturating_add(1);
            self.stamped += 1;
        }
    }

    fn eligible(&self, finished: u64) -> bool {
        self.stamped != 0 && self.entries[0].stamp <= finished
    }

    fn take_stamped(&mut self, frame: u64, finished: u64, limit: usize) -> (Vec<u64>, u64) {
        let mut ready = Vec::new();
        let mut waited_frames = 0u64;
        while ready.len() < limit && self.stamped > 0 && self.entries[0].stamp <= finished {
            let w = self.entries.pop_front().unwrap();
            waited_frames += frame.saturating_sub(w.frame);
            ready.push(w.slot);
            self.stamped -= 1;
        }
        (ready, waited_frames)
    }
}

static QUEUE: Mutex<Queue> = Mutex::new(Queue::new());
/// Lock-free mirror of `!QUEUE.entries.is_empty()` so [`send`] skips locking
/// `QUEUE` when idle.
static HAS_WAITING: AtomicBool = AtomicBool::new(false);

/// `desc_view_pool_free` as it was (`apps/larp` `hooks`), as an address;
/// 0 until the detour is placed.
static PUSH: AtomicUsize = AtomicUsize::new(0);

const DEFERRED: usize = 0;
const PUSHED: usize = 1;
const OVER_LIMIT: usize = 2;
const WAITED_FRAMES: usize = 3;
/// Host slots made null while their slot waits here: of texture and other
/// views (must be 0: `crate::texevents::freed_held` keeps a registry
/// texture's), of buffer views (the draws' pass over the buffer views picked
/// by index, `crate::draw`, looks at a freed one again and makes it null).
#[cfg_attr(not(feature = "diagnostics"), allow(dead_code))]
const NULLED_WAITING: usize = 4;
const COUNTS: usize = 6;
static FRAME: [AtomicU64; COUNTS] = [const { AtomicU64::new(0) }; COUNTS];
static MOST: AtomicU64 = AtomicU64::new(0);
static LIMIT_SAID: AtomicBool = AtomicBool::new(false);
/// The slots in [`QUEUE`], by their record's address, so host descriptor
/// mirroring keeps showing a freed slot's view (including buffer views) until
/// [`send`] finishes waiting for in-flight GPU submissions (pull request 209).
static WAITING: Mutex<Option<std::collections::HashSet<u64>>> = Mutex::new(None);
/// Fast-path count of entries in [`WAITING`] to avoid locking when empty.
static WAITING_COUNT: AtomicUsize = AtomicUsize::new(0);

/// Whether the `desc_view_pool_free` detour is installed and holding freed
/// view slots back until in-flight GPU work finishes.
pub(crate) fn active() -> bool {
    PUSH.load(Relaxed) != 0
}

/// Whether the slot at `slot` (its record's address) waits here for its push
/// back to the title's pool.
pub(crate) fn waits(slot: u64) -> bool {
    if WAITING_COUNT.load(Acquire) == 0 {
        return false;
    }
    WAITING.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|w| w.contains(&slot))
}

/// The detour is placed: `push` is `desc_view_pool_free` as it was.
pub fn placed(push: usize) {
    PUSH.store(push, Relaxed);
}

/// The title freed the view slot at `slot` (its record's address), and the
/// layer has been told: the record reads as no view from here on, and the
/// slot goes back to the title's pool when no list in flight can name it
/// (module comment). The slots that can go back now do.
pub fn defer(slot: u64) {
    // Register in WAITING before clearing the record's tag word so a concurrent
    // HostHeap::make_from that sees tag == 0 always observes waits(slot) == true
    // and preserves the live host descriptor until in-flight GPU work finishes.
    if WAITING
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get_or_insert_with(Default::default)
        .insert(slot)
    {
        WAITING_COUNT.fetch_add(1, Release);
    }
    // A write of the record, counted as the layer's writes are
    // (`crate::descriptor::writing`).
    {
        let _writing = crate::descriptor::writing(slot);
        // SAFETY: the slot's record, which the title gave up with this call
        // and which no thread writes until the pool hands the slot out
        // again; the push writes this word.
        unsafe { (slot as *mut u32).write_unaligned(0) };
    }
    FRAME[DEFERRED].fetch_add(1, Relaxed);
    #[cfg(feature = "diagnostics")]
    WAITING.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Default::default).insert(slot);
    drain(PUSH.load(Relaxed), Some(slot));
}

/// Returns eligible slots. When pacing is enabled, both callers share the
/// same soft per-frame budget.
pub(crate) fn send() {
    let push = PUSH.load(Relaxed);
    if push != 0 && HAS_WAITING.load(Acquire) {
        drain(push, None);
    }
}

fn drain(push: usize, insert: Option<u64>) {
    let paced = pace::enabled();
    let mut q = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
    let frame = crate::frame::current();
    let mut over_limit = false;
    if let Some(slot) = insert {
        q.push(slot, frame);
        MOST.fetch_max(q.entries.len() as u64, Relaxed);
        HAS_WAITING.store(true, Release);
        over_limit = q.entries.len() > LIMIT;
    }
    if over_limit {
        FRAME[OVER_LIMIT].fetch_add(1, Relaxed);
        if !LIMIT_SAID.swap(true, Relaxed) {
            tracing::warn!(
                "freed view slots: more than {LIMIT} wait to go back to the title's pool; none goes back before its \
                 lists have finished (said once; counted in the periodic line)"
            );
        }
    }
    if q.entries.is_empty() {
        HAS_WAITING.store(false, Release);
        return;
    }
    if push == 0 {
        return;
    }
    let finished = crate::host::finished();
    // Only `send()` (`insert.is_none()`) on the ordered submission path may
    // stamp, reading `started` after checking `may_stamp()`.
    if insert.is_none() {
        let can_stamp = may_stamp();
        q.stamp(frame, crate::host::started(), can_stamp, frames_for(swap_buffers()));
    }
    if !q.eligible(finished) {
        return;
    }
    let depth = q.entries.len();
    let age = frame.saturating_sub(q.entries[0].frame);
    let permit = if paced {
        q.pace.claim(frame, depth, age)
    } else {
        pace::Permit::Unlimited
    };
    if permit == pace::Permit::Busy {
        return;
    }
    let mut left = q.stamped;
    loop {
        let (ready, waited_frames) = q.take_stamped(frame, finished, permit.limit().min(left));
        HAS_WAITING.store(!q.entries.is_empty(), Release);
        drop(q);
        let count = ready.len();
        let clock = paced.then(Instant::now);
        finish_send(push, ready, waited_frames);
        let cost = clock.map_or(0, |t| t.elapsed().as_nanos() as u64);
        if !permit.owns_budget() {
            break;
        }
        q = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
        left = left.saturating_sub(count);
        let more = left != 0 && q.eligible(finished) && crate::frame::current() == frame;
        let again = more && insert.is_none() && permit == pace::Permit::Normal;
        if !q.pace.charge(cost, again) {
            break;
        }
    }
}

fn finish_send(push: usize, ready: Vec<u64>, waited_frames: u64) {
    if waited_frames > 0 {
        FRAME[WAITED_FRAMES].fetch_add(waited_frames, Relaxed);
    }
    if ready.is_empty() {
        return;
    }
    FRAME[PUSHED].fetch_add(ready.len() as u64, Relaxed);
    // SAFETY: `desc_view_pool_free(slot)` as it was, for a slot the title
    // freed and nothing has taken since; a compare-and-exchange loop on the
    // pool's list, on any thread.
    let push: extern "system" fn(u64) -> u64 = unsafe { std::mem::transmute(push) };
    for slot in ready {
        release_ready_slot(
            slot,
            |s| {
                // Before the push: once the pool has the slot, a view written there
                // on another thread is made at once and must find no hold.
                crate::texevents::slot_returning(s);
                crate::descriptor::view_slot_returning(s);
            },
            |s| {
                push(s);
            },
        );
    }
}

fn release_ready_slot(slot: u64, mut on_clear: impl FnMut(u64), mut push_slot: impl FnMut(u64)) {
    // End the hold in WAITING before clearing so `HostHeap::make_from` sees
    // `waits(slot) == false` and actually nulls the descriptor & retires any
    // pinned texture, while the title pool still cannot reuse `slot` until
    // `push_slot` runs last.
    if WAITING
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_mut()
        .is_some_and(|w| w.remove(&slot))
    {
        WAITING_COUNT.fetch_sub(1, Release);
    }
    on_clear(slot);
    push_slot(slot);
}

/// Diagnostics: the host slot of the title slot at `handle` was made null;
/// `buffer`: it held a buffer view. Counted if the slot waits here; of
/// texture and other views, counted by `what` it showed (the texture's
/// description) for the periodic line, and the first [`SAID`] since the
/// start or the title's last frame reset ([`frame_reset`]) said with `how`
/// (who made it null). What it showed, if it was so counted.
#[cfg_attr(not(feature = "diagnostics"), allow(unused_variables))]
pub(crate) fn nulled(handle: u64, buffer: bool, what: impl FnOnce() -> String, how: impl FnOnce() -> String) -> Option<String> {
    #[cfg(feature = "diagnostics")]
    if PUSH.load(Relaxed) != 0
        && WAITING.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|w| w.contains(&handle))
    {
        FRAME[NULLED_WAITING + usize::from(buffer)].fetch_add(1, Relaxed);
        if !buffer {
            let what = what();
            if NULLED_SAID.fetch_add(1, Relaxed) < SAID {
                tracing::trace!(
                    "freed view slots: the host slot of {handle:#x} made null while the slot is held back: it showed \
                     {what}; {} (frame {})",
                    how(),
                    crate::frame::current()
                );
            }
            *NULLED_BY.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Default::default).entry(what.clone()).or_insert(0) += 1;
            return Some(what);
        }
    }
    None
}

/// The title's frame reset begins (`crate::dlss::resetting`): diagnostics
/// builds say the next [`SAID`] nulls of [`nulled`] again, those of what the
/// reset releases.
pub(crate) fn frame_reset() {
    #[cfg(feature = "diagnostics")]
    {
        NULLED_SAID.store(0, Relaxed);
        tracing::debug!("freed view slots: the title's frame reset begins (frame {})", crate::frame::current());
    }
}

/// The nulls [`nulled`] says at most, from the start and from each frame
/// reset.
#[cfg(feature = "diagnostics")]
const SAID: u64 = 200;
#[cfg(feature = "diagnostics")]
static NULLED_SAID: AtomicU64 = AtomicU64::new(0);
/// Since the last line: the nulls [`nulled`] counted of texture and other
/// views, by what the slot showed.
#[cfg(feature = "diagnostics")]
static NULLED_BY: Mutex<Option<std::collections::HashMap<String, u64>>> = Mutex::new(None);

/// The periodic line (diagnostics builds): per frame, the frees held back
/// and the slots pushed, how long they waited, those pushed early for the
/// limit (must be 0), and the host slots made null while they waited
/// ([`nulled`]), then those of texture and other views by what they showed.
pub(crate) fn line(frames: f64) {
    #[cfg(feature = "diagnostics")]
    {
        let c: [f64; COUNTS] = std::array::from_fn(|i| FRAME[i].swap(0, Relaxed) as f64);
        let waiting = QUEUE.lock().unwrap_or_else(|e| e.into_inner()).entries.len();
        if c[DEFERRED] > 0.0 || waiting > 0 {
            tracing::debug!(
                "freed view slots per frame: {:.1} held back from the title's pool, {:.1} given back (after {:.1} frames \
                 on average), {:.2} frees above {LIMIT} waiting (expected 0); host slots made \
                 null while their slot was held back: of texture and other views {:.2} (expected 0), of buffer views \
                 {:.2}; now {waiting} wait, the most since the start {}",
                c[DEFERRED] / frames,
                c[PUSHED] / frames,
                if c[PUSHED] > 0.0 { c[WAITED_FRAMES] / c[PUSHED] } else { 0.0 },
                c[OVER_LIMIT] / frames,
                c[NULLED_WAITING] / frames,
                c[NULLED_WAITING + 1] / frames,
                MOST.load(Relaxed),
            );
        }
        let by = NULLED_BY.lock().unwrap_or_else(|e| e.into_inner()).take().unwrap_or_default();
        if !by.is_empty() {
            let mut by: Vec<(String, u64)> = by.into_iter().collect();
            by.sort_unstable_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
            let kinds = by.len();
            let most: Vec<String> = by.iter().take(16).map(|(what, n)| format!("{n} of {what}")).collect();
            tracing::debug!(
                "freed view slots: host slots of texture and other views made null while held back since the last \
                 line, by what they showed ({kinds} kinds, the 16 most): {}",
                most.join("; ")
            );
        }
    }
    #[cfg(not(feature = "diagnostics"))]
    let _ = frames;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wait_frames_follow_swap_chain_depth() {
        assert_eq!(frames_for(2), 4);
        assert_eq!(frames_for(3), 4);
        assert_eq!(frames_for(4), 5);
        assert_eq!(frames_for(8), 9);
    }

    #[test]
    fn only_the_actual_worker_can_stamp_while_busy() {
        assert!(stamp_allowed(false, || panic!("idle path never needs TLS")));
        assert!(stamp_allowed(true, || true));
        assert!(!stamp_allowed(true, || false));
        let impostor = std::thread::Builder::new()
            .name("larp-submit-ahead".into())
            .spawn(|| stamp_allowed(true, crate::submitahead::on_worker))
            .unwrap();
        assert!(!impostor.join().unwrap());
    }

    #[test]
    fn defer_and_busy_non_worker_cannot_stamp_even_on_a_fast_gpu() {
        let mut queue = Queue::new();
        queue.push(32, 1);
        let wait = frames_for(3);
        assert!(queue.take_ready(20, 7).0.is_empty());
        queue.stamp(20, 8, false, wait);
        assert_eq!(queue.stamped, 0);
        assert!(queue.take_ready(20, 8).0.is_empty());
        queue.stamp(20, 8, true, wait);
        assert_eq!(queue.entries[0].stamp, 9);
        assert!(queue.take_ready(20, 8).0.is_empty());
        queue.stamp(21, 10, false, wait);
        assert_eq!(queue.take_ready(21, 9), (vec![32], 20));
        assert_eq!(queue.stamped, 0);
    }

    #[test]
    fn slots_pass_the_frame_and_submission_gates_in_order() {
        let mut queue = Queue::new();
        for (slot, frame) in [(32, 1), (64, 2)] {
            queue.push(slot, frame);
        }
        let wait = frames_for(3);
        for frame in 1..5 {
            queue.stamp(frame, 9, true, wait);
            assert_eq!(queue.stamped, 0);
        }
        queue.stamp(5, 10, true, wait);
        assert_eq!(queue.stamped, 1);
        assert_eq!(queue.entries[0].stamp, 11);
        assert!(queue.take_ready(5, 10).0.is_empty());
        queue.stamp(6, 11, true, wait);
        assert_eq!(queue.take_ready(6, 11).0, [32]);
        assert_eq!(queue.take_ready(6, 12).0, [64]);
        assert!(queue.entries.is_empty());
    }

    #[test]
    fn pressure_never_returns_an_unstamped_or_unfinished_slot() {
        let mut queue = Queue::new();
        for slot in 1..=LIMIT as u64 + 1 {
            queue.push(slot, 1);
        }
        assert!(queue.take_ready(5, 9).0.is_empty());
        queue.stamp(5, 9, true, frames_for(3));
        queue.push(0, 5);
        assert!(queue.take_ready(5, 9).0.is_empty());
        assert_eq!(queue.take_ready(5, 10).0.len(), LIMIT + 1);
        assert_eq!(queue.stamped, 0);
        assert_eq!(queue.entries.len(), 1);
        assert_eq!(queue.entries[0].slot, 0);
    }

    fn ref_take_ready(
        q: &mut VecDeque<Waiting>,
        frame: u64,
        started: u64,
        finished: u64,
        can_stamp: bool,
    ) -> (Vec<u64>, u64) {
        if can_stamp {
            for w in q.iter_mut() {
                if w.stamp == 0 && frame >= w.frame + 4 {
                    w.stamp = started + 1;
                }
            }
        }
        let mut ready = Vec::new();
        let mut waited_frames = 0u64;
        while let Some(w) = q.front() {
            if w.stamp == 0 || finished < w.stamp {
                break;
            }
            waited_frames += frame.saturating_sub(w.frame);
            ready.push(w.slot);
            q.pop_front();
        }
        (ready, waited_frames)
    }

    #[test]
    fn queue_stamp_cursor_matches_full_scan() {
        let mut fast = Queue::new();
        let mut reference: VecDeque<Waiting> = VecDeque::new();
        let mut slot = 0x1000u64;
        let mut frame = 1u64;
        let mut started = 1u64;
        let mut finished = 0u64;

        let check_invariant = |q: &Queue, r: &VecDeque<Waiting>| {
            assert_eq!(q.entries.len(), r.len());
            assert!(q.stamped <= q.entries.len());
            for (i, (a, b)) in q.entries.iter().zip(r.iter()).enumerate() {
                assert_eq!((a.slot, a.frame, a.stamp), (b.slot, b.frame, b.stamp));
                if i < q.stamped {
                    assert_ne!(a.stamp, 0, "prefix index {i} must be stamped");
                } else {
                    assert_eq!(a.stamp, 0, "suffix index {i} must be unstamped");
                }
            }
        };

        for step in 0..400u64 {
            if step % 20 == 0 {
                frame += 1;
            }
            if step % 7 == 0 {
                started += 1;
            }
            if step % 11 == 0 && finished < started {
                finished += 1;
            }
            for _ in 0..5 {
                slot += 0x20;
                fast.push(slot, frame);
                reference.push_back(Waiting { slot, frame, stamp: 0 });
                let can_stamp = step % 3 == 0;
                fast.stamp(frame, started, can_stamp, frames_for(3));
                let got = fast.take_ready(frame, finished);
                let exp = ref_take_ready(&mut reference, frame, started, finished, can_stamp);
                assert_eq!(got, exp);
                check_invariant(&fast, &reference);
            }
        }

        frame += 4;
        fast.stamp(frame, started, true, frames_for(3));
        for done in [started, started + 1] {
            assert_eq!(fast.take_ready(frame, done), ref_take_ready(&mut reference, frame, started, done, true));
            check_invariant(&fast, &reference);
        }
    }

    #[test]
    #[ignore = "benchmark"]
    fn benchmark_slotfree_cursor_vs_full_scan() {
        use std::time::Instant;

        let mut fast = Queue::new();
        let mut old: VecDeque<Waiting> = VecDeque::new();
        for f in 1..=5u64 {
            for i in 0..2_800u64 {
                let s = (f << 20) + i * 32;
                fast.push(s, f);
                old.push_back(Waiting { slot: s, frame: f, stamp: 0 });
            }
        }
        fast.stamp(5, 9, true, frames_for(3));
        let _ = fast.take_ready(5, 9);
        let _ = ref_take_ready(&mut old, 5, 9, 9, true);

        let defers = 2_800u64;
        let t0 = Instant::now();
        for i in 0..defers {
            let s = (6u64 << 20) + i * 32;
            old.push_back(Waiting { slot: s, frame: 5, stamp: 0 });
            let (ready, _) = ref_take_ready(&mut old, 5, 9, 9, false);
            std::hint::black_box(ready);
        }
        let old_dt = t0.elapsed();

        let t1 = Instant::now();
        for i in 0..defers {
            let s = (6u64 << 20) + i * 32;
            fast.push(s, 5);
            let (ready, _) = fast.take_ready(5, 9);
            std::hint::black_box(ready);
        }
        let new_dt = t1.elapsed();

        eprintln!(
            "{defers} defers in one frame (2,800 stamped + 8,400 queued): old(O(N^2) rescan)={:.3} ms -> new(O(1) cursor)={:.3} ms, speedup={:.1}x",
            old_dt.as_secs_f64() * 1e3,
            new_dt.as_secs_f64() * 1e3,
            old_dt.as_secs_f64() / new_dt.as_secs_f64(),
        );
    }

    #[test]
    fn release_ready_slot_drops_wait_before_clear_and_before_pool_push() {
        let slot = 0xDEAD_BEEF_1234_u64;
        {
            let mut waiting = WAITING.lock().unwrap_or_else(|e| e.into_inner());
            let set = waiting.get_or_insert_with(Default::default);
            if set.insert(slot) {
                WAITING_COUNT.fetch_add(1, Release);
            }
        }
        assert!(waits(slot));
        let events = std::cell::RefCell::new(Vec::new());
        super::release_ready_slot(
            slot,
            |s| events.borrow_mut().push(("clear", s, waits(s))),
            |s| events.borrow_mut().push(("push", s, waits(s))),
        );
        assert_eq!(*events.borrow(), [("clear", slot, false), ("push", slot, false)]);
        assert!(!waits(slot));
    }
}
