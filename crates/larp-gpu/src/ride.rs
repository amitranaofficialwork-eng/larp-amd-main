//! Benchmark-only estimates. Frame boundaries follow the ride's measured
//! presents. Workers record concurrently, so individual operations may land
//! in an adjacent interval. CPU durations across threads can overlap.
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::time::Instant;

static ACTIVE: AtomicBool = AtomicBool::new(false);
static TRANSFERS: AtomicBool = AtomicBool::new(false);

macro_rules! metrics {
    ($($key:ident),+ $(,)?) => {
        #[derive(Clone, Copy)]
        #[repr(usize)]
        pub(crate) enum Metric { $($key),+ }
        const NAMES: &[&str] = &[$(stringify!($key)),+];
    };
}

metrics!(
    HostFrames,
    QueueIdleUs,
    PrepUs,
    PipelineWaitUs,
    SubmitLockUs,
    BlockedUs,
    StepsUs,
    PreludeUs,
    TextureStageUs,
    SmallSendUs,
    HeapSendUs,
    EarlyHeapUs,
    CopySignalUs,
    CopyLists,
    HeapCopyBytes,
    HeapBatches,
    ScatterSmall,
    ScatterInvalid,
    ScatterEligible,
    ScatterUnavailable,
    ScatterBatches,
    ScatterDispatches,
    ScatterBytes,
    DirectWrites,
    DirectBytes,
    DirectBusy,
    DirectPending,
    TilesSendUs,
    ExecuteUs,
    MipOps,
    MipSendUs,
    MipPrepareUs,
    MipResolveUs,
    MipRecordUs,
    MipSlotsUs,
    EventTakeUs,
    UnreadUs,
    EventUploads,
    EventDrainUs,
    SlotsUs,
    TitleBatches,
    GlobalEntries,
    FullGlobals,
    Widened,
    AnyAccess,
    TextureEntries,
    SyncWaits,
    HairDirect,
    HairIndirect,
    ConstantCopies,
    EligibleSources,
    ScopedSources,
    FallbackSources,
);
use Metric::*;
type Counts = [u64; NAMES.len()];
static COUNTERS: [AtomicU64; NAMES.len()] = [const { AtomicU64::new(0) }; NAMES.len()];

#[inline]
pub(crate) fn active() -> bool {
    ACTIVE.load(Relaxed)
}

/// Transfer-only profiling skips per-barrier and per-draw instrumentation.
#[inline]
pub(crate) fn transfers() -> bool {
    TRANSFERS.load(Relaxed)
}

#[inline]
pub(crate) fn add(key: Metric, count: u64) {
    if count != 0 {
        COUNTERS[key as usize].fetch_add(count, Relaxed);
    }
}

/// Split texture preparation without reading the clock outside a ride.
pub(crate) fn lap(clock: &mut Option<Instant>, key: Metric) {
    if let Some(start) = clock {
        let now = Instant::now();
        add(key, now.duration_since(*start).as_micros() as u64);
        *start = now;
    }
}

fn take() -> Counts {
    COUNTERS.each_ref().map(|v| v.swap(0, Relaxed))
}

#[derive(Default)]
pub struct Profile {
    sampling: bool,
    transfers_only: bool,
    samples: Vec<Counts>,
}

impl Profile {
    /// Called before the first interval of each route, including its lead-in.
    /// Opt in via LARP_BENCH_PROFILE=heap (transfers) or 1 (full).
    pub fn begin(&mut self) {
        let Ok(value) = std::env::var("LARP_BENCH_PROFILE") else {
            return;
        };
        match value.trim().to_ascii_lowercase().as_str() {
            "heap" => self.start_transfer_mode(true),
            "1" | "on" | "true" => self.start(),
            _ => {}
        }
    }

    #[doc(hidden)]
    pub fn start(&mut self) {
        self.start_transfer_mode(false);
    }

    fn start_transfer_mode(&mut self, transfers_only: bool) {
        if self.samples.is_empty() {
            self.samples.reserve(4096);
        }
        self.sampling = true;
        self.transfers_only = transfers_only;
        take();
        TRANSFERS.store(true, Relaxed);
        ACTIVE.store(!transfers_only, Relaxed);
    }

    pub fn present(&mut self, measured: bool) {
        if self.sampling {
            let counts = take();
            if measured {
                self.samples.push(counts);
            }
        }
    }

    /// Format and write only after timing has stopped. Missing diagnostics
    /// must never prevent the ordinary benchmark from being saved.
    pub fn save(&self, folder: &std::path::Path, when: &str, frames: &[f32]) {
        if !self.sampling {
            return;
        }
        ACTIVE.store(false, Relaxed);
        TRANSFERS.store(false, Relaxed);
        if self.samples.len() != frames.len() {
            tracing::warn!(
                samples = self.samples.len(),
                frames = frames.len(),
                "ride profile incomplete"
            );
            return;
        }
        let (csv, total, middle, n) = summarize(frames, &self.samples);
        tracing::info!(
            transfers_only = self.transfers_only,
            scatter_enabled = crate::host::heap_scatter_on(),
            batches = total[HeapBatches as usize],
            small = total[ScatterSmall as usize],
            invalid = total[ScatterInvalid as usize],
            eligible = total[ScatterEligible as usize],
            unavailable = total[ScatterUnavailable as usize],
            scattered = total[ScatterBatches as usize],
            dispatches = total[ScatterDispatches as usize],
            scatter_bytes = total[ScatterBytes as usize],
            heap_copy_bytes = total[HeapCopyBytes as usize],
            copy_lists = total[CopyLists as usize],
            "ride profile: heap transfers"
        );
        tracing::info!(
            direct_requested = crate::heapfeed::direct_wanted(),
            writes = total[DirectWrites as usize],
            bytes = total[DirectBytes as usize],
            busy = total[DirectBusy as usize],
            pending = total[DirectPending as usize],
            "ride profile: direct writes"
        );
        let avg = |key: Metric| total[key as usize] as f64 / (1000.0 * frames.len().max(1) as f64);
        tracing::info!(
            early_heap_ms = avg(EarlyHeapUs),
            late_heap_ms = avg(HeapSendUs),
            copy_signal_ms = avg(CopySignalUs),
            tiles_ms = avg(TilesSendUs),
            mip_prepare_ms = avg(MipPrepareUs),
            mip_resolve_ms = avg(MipResolveUs),
            mip_record_ms = avg(MipRecordUs),
            mip_publish_ms = avg(MipSlotsUs),
            "ride profile: transfer CPU ms per frame"
        );
        if !self.transfers_only {
            // Report the effective switch even on routes without any copies.
            // Only the counts establish actual use.
            tracing::info!(
                scoped_enabled = crate::host::scoped_constant_copies(),
                copies = total[ConstantCopies as usize],
                eligible_sources = total[EligibleSources as usize],
                scoped_sources = total[ScopedSources as usize],
                fallback_sources = total[FallbackSources as usize],
                title_batches = total[TitleBatches as usize],
                full_globals = total[FullGlobals as usize],
                sync_waits = total[SyncWaits as usize],
                widened = total[Widened as usize],
                any_access = total[AnyAccess as usize],
                hair_direct = total[HairDirect as usize],
                hair_indirect = total[HairIndirect as usize],
                "ride profile: recorded commands"
            );
        }
        if n > 0 {
            let ms = |key: Metric| middle[key as usize] as f64 / (1000.0 * n as f64);
            tracing::info!(
                frames = n,
                prep_ms = ms(PrepUs),
                idle_ms = ms(QueueIdleUs),
                texture_stage_ms = ms(TextureStageUs),
                mip_ms = ms(MipSendUs),
                take_ms = ms(EventTakeUs),
                unread_ms = ms(UnreadUs),
                drain_ms = ms(EventDrainUs),
                slots_ms = ms(SlotsUs),
                uploads = middle[EventUploads as usize],
                mip_ops = middle[MipOps as usize],
                "ride profile: measured seconds 31-37, ms per frame (unread included in take)"
            );
        }
        let dir = folder.join("profiles");
        let name = format!("{}.csv", when.replace(' ', "_").replace(':', "-"));
        if let Err(e) =
            std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(dir.join(name), csv))
        {
            tracing::warn!(%e, "ride profile write failed");
        }
    }
}

#[test]
fn lead_in_is_discarded_and_cancelling_stops_sampling() {
    let mut profile = Profile::default();
    profile.start_transfer_mode(true);
    assert!(transfers());
    assert!(!active());
    add(ScatterBytes, 2048);
    profile.present(true);
    assert_eq!(profile.samples[0][ScatterBytes as usize], 2048);
    drop(profile);
    assert!(!transfers());
    let mut profile = Profile::default();
    profile.start();
    assert!(active() && transfers());
    add(ConstantCopies, 3);
    profile.present(false);
    add(ConstantCopies, 1);
    profile.present(true);
    assert_eq!(profile.samples.len(), 1);
    assert_eq!(profile.samples[0][ConstantCopies as usize], 1);
    drop(profile);
    assert!(!active());
    assert!(!transfers());
}

impl Drop for Profile {
    fn drop(&mut self) {
        if self.sampling {
            ACTIVE.store(false, Relaxed);
            TRANSFERS.store(false, Relaxed);
        }
    }
}

fn summarize(frames: &[f32], samples: &[Counts]) -> (String, Counts, Counts, usize) {
    use std::fmt::Write;
    let mut csv = format!("frame,second,frame_ms,{}\r\n", NAMES.join(","));
    let (mut second, mut passed) = (1u32, 0.0f64);
    let mut total = [0; NAMES.len()];
    let mut middle = [0; NAMES.len()];
    let mut count = 0;
    for (i, (&ms, sample)) in frames.iter().zip(samples).enumerate() {
        // Same assignment as bench::curve: the frame crossing a second
        // belongs to the bucket that just ended, including long frames.
        let selected = (31..=37).contains(&second);
        count += usize::from(selected);
        let _ = write!(csv, "{},{second},{ms:.4}", i + 1);
        for (j, &v) in sample.iter().enumerate() {
            total[j] += v;
            if selected {
                middle[j] += v;
            }
            let _ = write!(csv, ",{v}");
        }
        csv.push_str("\r\n");
        passed += f64::from(ms);
        while passed >= 1000.0 {
            second += 1;
            passed -= 1000.0;
        }
    }
    (csv, total, middle, count)
}

#[test]
fn profile_matches_curve_boundaries_and_includes_the_partial_tail() {
    let mut s = [0; NAMES.len()];
    s[ConstantCopies as usize] = 3;
    let (text, total, middle, n) = summarize(&[30_000., 999., 1., 6000., 20.], &[s; 5]);
    let seconds: Vec<_> = text
        .lines()
        .skip(1)
        .map(|r| r.split(',').nth(1).unwrap())
        .collect();
    assert_eq!(seconds, ["1", "31", "31", "32", "38"]);
    assert_eq!(
        (
            total[ConstantCopies as usize],
            middle[ConstantCopies as usize],
            n
        ),
        (15, 9, 3)
    );
}
