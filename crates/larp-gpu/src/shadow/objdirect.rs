//! `LARP_OBJECT_DIRECT=1` (opt-in, default off; LarpCity #5707, after Nipeno's
//! `RicerBoy/DropItLikeItsHot#289` design): a buffer object's copy in card
//! memory the CPU maps (`Shadow::uploaded_copy`), and the whole object
//! written there in place at a write lock's close, where that is as safe as
//! the queued upload it replaces.
//!
//! The rule is the fed heap's (`crate::heapfeed::direct_may_write`), with
//! the object as its one stripe: the newest submission whose take of the
//! queued uploads (`owned_sends`) took an upload of the copy, or pending
//! while one waits for a take; and the first submission that can see the
//! newest write in place, numbered by the host submissions' cut
//! (`crate::heapfeed::direct_cut`). A close's upload is queued as before
//! while a queued upload of the copy has not run, while a submission in
//! flight is the first to see the copy's newest write in place, or while a
//! cut submission has not been handed to the card yet (`post_cut`). The
//! decision is made under `OWNED_SENDS` (so in order with the uploads queued
//! around it); the close enters the shared write epoch under it too, and the
//! bytes are written under the copy's own lock with `OWNED_SENDS` let go,
//! inside the close's call, so before any title submission that comes after
//! the close. `heapfeed::cut` waits for the epoch, bumping it under the same
//! lock, so it cannot miss an in-flight close.
//!
//! PCIe safety: the copy's mapping is write-combined card memory. It is only
//! ever written (title memory is read beside it, never the card back, not
//! even by diagnostics: [`check`] excludes direct objects from every
//! read-back path). The write-combining drain after the bytes land is an
//! `SFENCE` on x86-64 (cheaper than a full `SeqCst` fence); other
//! architectures keep the `SeqCst` fence.

use std::cell::RefCell;
use std::ops::Range;
use std::sync::atomic::{AtomicU64, Ordering::{Relaxed, Release}};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use super::{OWNED_SENDS, OWNED_WAITING, OwnedSend, Shadow};

/// Page-sized stripe granularity for per-subrange marks and dirty-hash tracking (4 KiB).
pub(super) const STRIPE: usize = 4096;

/// A stripe's mark while a queued upload covering it waits for a take.
const PENDING: u64 = u64::MAX;

/// Max retained capacity of the thread-local title snapshot buffer (4 MiB).
const SNAPSHOT_KEEP: usize = 4 << 20;

thread_local! {
    /// Reusable cached-RAM buffer for reading and hashing title bytes before
    /// copying dirty stripes to write-combined `GPU_UPLOAD` or staging memory.
    static SNAPSHOT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    /// Reusable stripe classification scratch so steady-state closes do zero heap allocations.
    static STRIPE_PLAN: RefCell<StripePlan> = RefCell::new(StripePlan::default());
}

pub(super) fn with_snapshot<R>(len: usize, f: impl FnOnce(&mut [u8]) -> R) -> R {
    SNAPSHOT.with(|cell| match cell.try_borrow_mut() {
        Ok(mut buf) => {
            if buf.len() < len {
                buf.resize(len, 0);
            }
            let out = f(&mut buf[..len]);
            if buf.capacity() > SNAPSHOT_KEEP {
                buf.truncate(SNAPSHOT_KEEP);
                buf.shrink_to(SNAPSHOT_KEEP);
            }
            out
        }
        Err(_) => {
            let mut buf = vec![0u8; len];
            f(&mut buf)
        }
    })
}

fn with_stripe_plan<R>(f: impl FnOnce(&mut StripePlan) -> R) -> R {
    STRIPE_PLAN.with(|cell| match cell.try_borrow_mut() {
        Ok(mut plan) => f(&mut plan),
        Err(_) => {
            let mut plan = StripePlan::default();
            f(&mut plan)
        }
    })
}

#[inline]
pub(super) fn hash_stripe(bytes: &[u8]) -> blake3::Hash {
    blake3::hash(bytes)
}

fn parse_striped(value: Option<&str>) -> bool {
    !matches!(value.map(str::trim), Some("0" | "off" | "false" | "no" | "OFF" | "FALSE" | "NO"))
}

pub(super) fn striped_enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = parse_striped(std::env::var("LARP_OBJECT_STRIPED").ok().as_deref());
        if !on {
            tracing::info!("buffer objects: striped dirty-tracking disabled (LARP_OBJECT_STRIPED=0)");
        }
        on
    })
}

/// Per-object writer serialization and last-sent stripe content hashes.
pub(super) struct DirectState {
    hashes: Box<[Option<blake3::Hash>]>,
}

impl DirectState {
    /// Updates every stripe's hash from a full-object snapshot (`bytes.len() == len`).
    pub(super) fn record_full(&mut self, bytes: &[u8]) {
        for (s, slot) in self.hashes.iter_mut().enumerate() {
            let start = s * STRIPE;
            if start >= bytes.len() {
                *slot = None;
                break;
            }
            let end = (start + STRIPE).min(bytes.len());
            *slot = Some(hash_stripe(&bytes[start..end]));
        }
    }
}

/// What a buffer object's copy in card memory the CPU maps has.
pub(super) struct Direct {
    /// Where the CPU maps the copy's buffer (`len` bytes at least).
    map: usize,
    /// Object length in bytes.
    len: usize,
    /// Per-4KiB-stripe marks: `[last_queued_sub (or PENDING), first_sub_seeing_direct]`.
    marks: Box<[[AtomicU64; 2]]>,
    /// Held while bytes are written in place (and by the check), so two
    /// closes write in turn. Taken with `OWNED_SENDS` held, in that order only.
    state: Mutex<DirectState>,
}

impl Direct {
    pub(super) fn new(map: *mut u8, len: usize) -> Direct {
        let stripes = len.max(1).div_ceil(STRIPE);
        let marks: Vec<[AtomicU64; 2]> = (0..stripes).map(|_| [AtomicU64::new(0), AtomicU64::new(0)]).collect();
        let hashes = vec![None; stripes].into_boxed_slice();
        Direct {
            map: map as usize,
            len,
            marks: marks.into_boxed_slice(),
            state: Mutex::new(DirectState { hashes }),
        }
    }

    #[inline]
    fn stripe_range(&self, at: u64, len: u64) -> Range<usize> {
        let n = self.marks.len();
        if n == 0 || len == 0 {
            return 0..0;
        }
        let start = ((at as usize) / STRIPE).min(n);
        let end = (at.saturating_add(len) as usize).div_ceil(STRIPE).min(n);
        start..end.max(start)
    }

    /// Called under `OWNED_SENDS`. A queued fallback also takes this lock
    /// before reading, so it cannot pass an unfinished direct write.
    pub(super) fn lock(&self) -> MutexGuard<'_, DirectState> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Whole-object reservation (used when `LARP_OBJECT_STRIPED=0`).
    fn reserve_all(&self, finished: u64, cut: u64, post_cut: bool) -> Option<MutexGuard<'_, DirectState>> {
        if post_cut {
            return None;
        }
        for m in &self.marks {
            if !crate::heapfeed::direct_may_write(m[0].load(Relaxed), m[1].load(Relaxed), finished, cut) {
                return None;
            }
        }
        for m in &self.marks {
            m[1].fetch_max(cut + 1, Relaxed);
        }
        Some(self.lock())
    }
}

/// `LARP_OBJECT_DIRECT`: since the last line:
/// - `[0..2]`: closes/bytes written directly in place
/// - `[2..4]`: closes/bytes queued via staging + GPU `CopyBufferRegion`
/// - `[4..6]`: closes fully skipped / unchanged bytes skipped by striped hashing
static COUNTS: [AtomicU64; 6] = [const { AtomicU64::new(0) }; 6];

/// An upload of `shadow` covering `[at, at + len)` was queued (under
/// `OWNED_SENDS`): those stripes are pending until a take.
pub(super) fn queued(shadow: &Shadow, at: u64, len: u64) {
    if let Some(d) = &shadow.object_direct {
        for s in d.stripe_range(at, len) {
            d.marks[s][0].store(PENDING, Relaxed);
        }
    }
}

/// Submission `number` took the queued upload of `shadow` covering
/// `[at, at + len)` (under `OWNED_SENDS`; a take empties the list).
pub(super) fn taken(shadow: &Shadow, at: u64, len: u64, number: u64) {
    if let Some(d) = &shadow.object_direct {
        for s in d.stripe_range(at, len) {
            d.marks[s][0].store(number, Relaxed);
        }
    }
}

/// RAII guard for a single write entered via `direct_write_enter(1)`: guarantees
/// `SFENCE` + `direct_write_done` runs even on unwind so `wait_written` never deadlocks.
struct WriteEpoch(u64);

impl WriteEpoch {
    fn enter() -> Self {
        Self(crate::heapfeed::direct_write_enter(1))
    }
}

impl Drop for WriteEpoch {
    fn drop(&mut self) {
        crate::heapfeed::direct_write_done(self.0, 1);
    }
}

/// Whole-object fallback (`LARP_OBJECT_STRIPED=0`): writes the entire buffer
/// in place when all stripe marks allow it.
pub(super) fn written(shadow: &Arc<Shadow>) -> bool {
    let (Some(d), Some(object)) = (&shadow.object_direct, &shadow.uploaded) else { return false };
    let len = shadow.len as usize;
    let sends = OWNED_SENDS.lock().unwrap_or_else(|e| e.into_inner());
    let (finished, cut) = (crate::host::finished(), crate::heapfeed::direct_cut());
    let Some(writing) = d.reserve_all(finished, cut, crate::heapfeed::post_cut()) else {
        drop(sends);
        COUNTS[2].fetch_add(1, Relaxed);
        COUNTS[3].fetch_add(len as u64, Relaxed);
        return false;
    };
    let epoch = WriteEpoch::enter();
    #[cfg(feature = "diagnostics")]
    check::written(shadow);
    drop(sends);
    // SAFETY: the copy is mapped whole at `map`, `len` bytes at least;
    // written only under `state` lock.
    let into = unsafe { std::slice::from_raw_parts_mut(d.map as *mut u8, len) };
    #[cfg(feature = "diagnostics")]
    {
        with_snapshot(len, |beside| {
            if !crate::host::read_title(shadow.start as *const u8, beside) {
                beside.fill(0);
            }
            into.copy_from_slice(beside);
            crate::bufobj::sent(object, crate::bufobj::Sent::Close, beside);
        });
    }
    #[cfg(not(feature = "diagnostics"))]
    {
        if !crate::host::read_title(shadow.start as *const u8, into) {
            into.fill(0);
        }
        crate::bufobj::sent(object, crate::bufobj::Sent::Close, into);
    }
    drop(epoch);
    drop(writing);
    COUNTS[0].fetch_add(1, Relaxed);
    COUNTS[1].fetch_add(len as u64, Relaxed);
    true
}

fn push_run(runs: &mut Vec<(usize, usize)>, start: usize, end: usize) {
    if let Some(last) = runs.last_mut()
        && last.1 == start
    {
        last.1 = end;
    } else {
        runs.push((start, end));
    }
}

#[derive(Default)]
struct StripePlan {
    direct_stripes: Vec<(usize, blake3::Hash)>,
    queued_stripes: Vec<(usize, blake3::Hash)>,
    direct_runs: Vec<(usize, usize)>,
    queued_runs: Vec<(usize, usize)>,
    skipped_bytes: u64,
    direct_bytes: u64,
    queued_bytes: u64,
}

impl StripePlan {
    fn clear(&mut self) {
        self.direct_stripes.clear();
        self.queued_stripes.clear();
        self.direct_runs.clear();
        self.queued_runs.clear();
        self.skipped_bytes = 0;
        self.direct_bytes = 0;
        self.queued_bytes = 0;
    }
}

fn queued_send_ranges(base_offset: u64, queued_runs: &[(usize, usize)]) -> impl Iterator<Item = (u64, u64, u64)> + '_ {
    let mut cursor = 0u64;
    queued_runs.iter().map(move |&(run_start, run_end)| {
        let run_len = (run_end - run_start) as u64;
        let send_offset = base_offset + cursor;
        cursor += run_len;
        (send_offset, run_start as u64, run_len)
    })
}

impl Direct {
    fn classify_stripes(
        &self,
        state: &DirectState,
        snap: &[u8],
        finished: u64,
        cut: u64,
        post_cut: bool,
        plan: &mut StripePlan,
    ) {
        plan.clear();
        let len = snap.len();
        for s in 0..self.marks.len() {
            let start = s * STRIPE;
            if start >= len {
                break;
            }
            let end = (start + STRIPE).min(len);
            let h = hash_stripe(&snap[start..end]);
            if state.hashes[s] == Some(h) {
                plan.skipped_bytes += (end - start) as u64;
                continue;
            }
            let can_direct = !post_cut
                && crate::heapfeed::direct_may_write(
                    self.marks[s][0].load(Relaxed),
                    self.marks[s][1].load(Relaxed),
                    finished,
                    cut,
                );
            if can_direct {
                plan.direct_stripes.push((s, h));
                push_run(&mut plan.direct_runs, start, end);
                plan.direct_bytes += (end - start) as u64;
            } else {
                plan.queued_stripes.push((s, h));
                push_run(&mut plan.queued_runs, start, end);
                plan.queued_bytes += (end - start) as u64;
            }
        }
    }
}

/// Striped dirty-tracked close upload for a `LARP_OBJECT_DIRECT` buffer object.
/// Returns `true` when handled (skip, direct, queued sub-ranges, or OOM);
/// returns `false` if this shadow is not a direct object or `LARP_OBJECT_STRIPED=0`.
pub(super) fn close_striped(shadow: &Arc<Shadow>) -> bool {
    if !striped_enabled() {
        return false;
    }
    let (Some(direct), Some(object)) = (shadow.object_direct.as_deref(), shadow.uploaded.as_deref()) else {
        return false;
    };
    let len = shadow.len as usize;
    debug_assert_eq!(len, direct.len);
    let mut made: Option<crate::staging::Made> = None;

    with_snapshot(len, |snap| {
        with_stripe_plan(|plan| loop {
            let mut sends = OWNED_SENDS.lock().unwrap_or_else(|e| e.into_inner());
            let mut state = direct.lock();
            let (finished, cut, post_cut) =
                (crate::host::finished(), crate::heapfeed::direct_cut(), crate::heapfeed::post_cut());

            if !crate::host::read_title(shadow.start as *const u8, snap) {
                snap.fill(0);
            }

            direct.classify_stripes(&state, snap, finished, cut, post_cut, plan);

            if plan.queued_bytes > 0 {
                match sends.staging.cut_from(plan.queued_bytes, &mut made) {
                    Ok(piece) => {
                        let crate::staging::Piece { buffer: upload, offset, data, arena } = piece;
                        for (send_offset, at, run_len) in queued_send_ranges(offset, &plan.queued_runs) {
                            let cursor = (send_offset - offset) as usize;
                            // SAFETY: `piece` holds `plan.queued_bytes` bytes; `cursor + run_len <= plan.queued_bytes`.
                            unsafe {
                                std::ptr::copy_nonoverlapping(
                                    snap.as_ptr().add(at as usize),
                                    data.add(cursor),
                                    run_len as usize,
                                );
                            }
                            sends.sends.push(OwnedSend {
                                copy: shadow.clone(),
                                upload: upload.clone(),
                                offset: send_offset,
                                at,
                                len: run_len,
                                arena,
                            });
                        }
                        for &(s, h) in &plan.queued_stripes {
                            direct.marks[s][0].store(PENDING, Relaxed);
                            state.hashes[s] = Some(h);
                        }
                        OWNED_WAITING.store(true, Release);
                    }
                    Err(want) => {
                        drop(state);
                        drop(sends);
                        drop(made.take());
                        match want.make() {
                            Some(m) => {
                                made = Some(m);
                                continue;
                            }
                            None => {
                                super::no_upload(shadow);
                                return;
                            }
                        }
                    }
                }
            }

            if plan.direct_bytes > 0 {
                for &(s, h) in &plan.direct_stripes {
                    direct.marks[s][1].fetch_max(cut + 1, Relaxed);
                    state.hashes[s] = Some(h);
                }
                let epoch = WriteEpoch::enter();
                drop(sends);
                drop(made);
                #[cfg(feature = "diagnostics")]
                check::written(shadow);
                for &(run_start, run_end) in &plan.direct_runs {
                    // SAFETY: `direct.map` maps `len` bytes and `state` serializes writers.
                    unsafe {
                        std::ptr::copy_nonoverlapping(
                            snap.as_ptr().add(run_start),
                            (direct.map + run_start) as *mut u8,
                            run_end - run_start,
                        );
                    }
                }
                drop(epoch);
                crate::bufobj::sent(object, crate::bufobj::Sent::Close, snap);
                drop(state);
            } else {
                crate::bufobj::sent(object, crate::bufobj::Sent::Close, snap);
                drop(state);
                drop(sends);
                drop(made);
            }

            if plan.skipped_bytes > 0 {
                COUNTS[5].fetch_add(plan.skipped_bytes, Relaxed);
            }
            if plan.direct_bytes > 0 {
                COUNTS[0].fetch_add(1, Relaxed);
                COUNTS[1].fetch_add(plan.direct_bytes, Relaxed);
            }
            if plan.queued_bytes > 0 {
                COUNTS[2].fetch_add(1, Relaxed);
                COUNTS[3].fetch_add(plan.queued_bytes, Relaxed);
            }
            if plan.direct_bytes == 0 && plan.queued_bytes == 0 {
                COUNTS[4].fetch_add(1, Relaxed);
            }
            return;
        })
    });
    true
}

/// Diagnostics, `LARP_OBJECT_DIRECT`: buffer objects' copies written in
/// place. Never reads the card back: the copies sit in write-combined card
/// memory, and a CPU read of them would crawl over PCIe, so direct objects
/// are excluded from every read-back and only their guard conditions are
/// re-checked here. Up to [`check::EACH`] copies a submission, in turn.
#[cfg(feature = "diagnostics")]
pub(crate) mod check {
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    use std::sync::{Arc, Mutex, Weak};

    use super::Shadow;

    /// Copies written in place checked a submission at most.
    pub(crate) const EACH: usize = 16;

    /// The copies written in place so far, by address.
    static COPIES: Mutex<Vec<(usize, Weak<Shadow>)>> = Mutex::new(Vec::new());
    static NEXT: AtomicU64 = AtomicU64::new(0);
    /// Since the last line: re-checked, passed over (a lock open, left, or an
    /// upload pending); direct copies are never read back over PCIe.
    static COUNTS: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

    /// `shadow` was written in place: watched from now on.
    pub(super) fn written(shadow: &Arc<Shadow>) {
        let at = Arc::as_ptr(shadow) as usize;
        let mut copies = COPIES.lock().unwrap_or_else(|e| e.into_inner());
        if !copies.iter().any(|(a, w)| *a == at && w.strong_count() > 0) {
            copies.retain(|(_, w)| w.strong_count() > 0);
            copies.push((at, Arc::downgrade(shadow)));
        }
    }

    /// At a submission: the next copies' guard conditions re-checked. The
    /// card's bytes are deliberately NOT read: write-combined card memory
    /// must never be read back over PCIe ([`super`]).
    pub(crate) fn sweep() {
        let picked: Vec<Arc<Shadow>> = {
            let copies = COPIES.lock().unwrap_or_else(|e| e.into_inner());
            if copies.is_empty() {
                return;
            }
            let from = NEXT.fetch_add(EACH as u64, Relaxed) as usize;
            (0..EACH.min(copies.len())).filter_map(|k| copies[(from + k) % copies.len()].1.upgrade()).collect()
        };
        let finished = crate::host::finished();
        for copy in picked {
            let (Some(object), Some(d)) = (&copy.uploaded, &copy.object_direct) else { continue };
            let pending = d.marks.iter().any(|m| m[0].load(Relaxed) > finished);
            // Under its lock, so a close writing in place meanwhile is
            // ordered against this look: the guards it decided by still hold.
            let _writing = d.lock();
            if object.lock_open() || !object.in_class() || pending {
                COUNTS[1].fetch_add(1, Relaxed);
                continue;
            }
            COUNTS[0].fetch_add(1, Relaxed);
        }
    }

    /// The line, since the last one.
    pub(super) fn line() {
        let [checked, passed] = std::array::from_fn(|i| COUNTS[i].swap(0, Relaxed));
        if checked + passed > 0 {
            tracing::debug!(
                "buffer objects' copies written in place (LARP_OBJECT_DIRECT): {checked} re-checked, \
                 {passed} passed over (a lock open, left the class or an upload pending); never read back over PCIe"
            );
        }
    }
}

/// `LARP_OBJECT_DIRECT`'s line with the frame line, when in use.
pub(crate) fn line(frames: f64) {
    if !crate::bufobj::direct_wanted() {
        return;
    }
    #[cfg(feature = "diagnostics")]
    check::line();
    let c: [u64; 6] = std::array::from_fn(|i| COUNTS[i].swap(0, Relaxed));
    let total_bytes = c[1] + c[3] + c[5];
    let dirty_bytes = c[1] + c[3];
    let direct_of_dirty_pct = if dirty_bytes == 0 {
        100.0
    } else {
        100.0 * c[1] as f64 / dirty_bytes as f64
    };
    let skipped_pct = if total_bytes == 0 {
        0.0
    } else {
        100.0 * c[5] as f64 / total_bytes as f64
    };
    tracing::info!(
        "buffer objects at closes (LARP_OBJECT_DIRECT=1) per frame: in-place {:.1} ({:.2} MB, {:.1}% of dirty), \
         unchanged skipped {:.1} whole ({:.2} MB, {:.1}% of total), queued GPU copy {:.1} ({:.2} MB)",
        c[0] as f64 / frames,
        c[1] as f64 / 1e6 / frames,
        direct_of_dirty_pct,
        c[4] as f64 / frames,
        c[5] as f64 / 1e6 / frames,
        skipped_pct,
        c[2] as f64 / frames,
        c[3] as f64 / 1e6 / frames,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mapped_first_write_serializes_closes_and_marks_the_next_cut() {
        let mut byte = 0u8;
        let direct = Direct::new(&raw mut byte, 1);
        let first = direct.reserve_all(8, 10, false).expect("new mapping has no pending copies");
        assert_eq!(direct.marks[0][1].load(Relaxed), 11);
        assert!(direct.state.try_lock().is_err());
        drop(first);
        assert!(direct.reserve_all(8, 10, false).is_some());
        assert!(direct.reserve_all(10, 11, false).is_none());
        assert!(direct.reserve_all(11, 11, false).is_some());
        assert_eq!(direct.marks[0][1].load(Relaxed), 12);
    }

    #[test]
    fn classify_stripes_routes_post_cut_and_busy_stripes_to_coalesced_queued_sends() {
        assert!(parse_striped(None));
        assert!(parse_striped(Some("1")));
        assert!(!parse_striped(Some("0")));
        assert!(!parse_striped(Some("off")));

        let mut backing = vec![0u8; 4 * STRIPE];
        let direct = Direct::new(backing.as_mut_ptr(), backing.len());
        let mut snap = vec![0x11u8; 4 * STRIPE];
        {
            let mut state = direct.lock();
            state.record_full(&snap);
        }
        // Modify stripes 1, 2 (adjacent) and 3; leave stripe 0 unchanged.
        snap[STRIPE] ^= 1;
        snap[2 * STRIPE + 17] ^= 0x80;
        snap[3 * STRIPE + 99] ^= 0x40;
        // Mark stripe 1 busy in-flight (`marks[1][1] = 11` with `finished = 10, cut = 11`).
        direct.marks[1][1].store(11, Relaxed);

        let mut plan = StripePlan::default();
        {
            let state = direct.lock();
            direct.classify_stripes(&state, &snap, 10, 11, false, &mut plan);
        }
        assert_eq!(plan.skipped_bytes, STRIPE as u64);
        assert_eq!(plan.queued_runs, vec![(STRIPE, 2 * STRIPE)]);
        assert_eq!(plan.direct_runs, vec![(2 * STRIPE, 4 * STRIPE)]);
        assert_eq!(
            queued_send_ranges(1024, &plan.queued_runs).collect::<Vec<_>>(),
            vec![(1024, STRIPE as u64, STRIPE as u64)]
        );

        // Under `post_cut == true`, all dirty stripes route to one coalesced queued run.
        {
            let state = direct.lock();
            direct.classify_stripes(&state, &snap, 10, 11, true, &mut plan);
        }
        assert_eq!(plan.direct_bytes, 0);
        assert_eq!(plan.queued_runs, vec![(STRIPE, 4 * STRIPE)]);
        assert_eq!(
            queued_send_ranges(512, &plan.queued_runs).collect::<Vec<_>>(),
            vec![(512, STRIPE as u64, 3 * STRIPE as u64)]
        );
    }
}
