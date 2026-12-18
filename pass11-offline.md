# Pass 11 · RX 6750 XT · 17 December 2026

**Keep 8.4 unchanged. Investigate when submissions become ready first.** The archives show no consistent gain in both throughput and frame pacing. This review used saved files and current source only. No game launch, GPU run, deployment or runtime edits.

## What improved

Historical warm rides, arithmetic means of each ride's reported metrics. Each row has its own comparison context.

| Reference session | Rides | FPS | 1% low | 0.1% low | P99 ms |
|---|---:|---:|---:|---:|---:|
| 7G | 2 | 36.010 | 23.915 | 21.305 | 39.076 |
| Final 8.4 prewarm off | 4 | 35.073 | 23.805 | 21.533 | 39.584 |
| Final 8.4 slow-key prewarm | 4 | 35.065 | 23.218 | 19.280 | 39.544 |
| Separate 8.4 HD1 A1+A2 | 4 | 35.303 | 23.333 | 20.435 | 39.655 |
| Separate 8.4 HD0 B1+B2 | 4 | 36.425 | 22.410 | 19.638 | 41.536 |

- [Historical results](benchmark%20history.md) show zero waits on the 35 seeded graphics keys across six S/S2 rides. Two unseen keys still waited. Average FPS stayed almost identical to prewarm off. The older 7G sample and 8.4 were recorded under different conditions, so the gap cannot establish a regression.
- In the separate unprofiled A/B/B/A on the same 8.4 binary, disabling `LARP_HEAP_DIRECT` gained 1.12 FPS but lost 0.92 and 0.80 FPS on the pooled lows and added 1.88 ms P99. P99 worsened in both B runs versus their respective A runs. Keep direct writes enabled.
- [10A and 10C](pass10-offline.md) have CPU evidence for the lifetime and reservation fixes. The common successful upload takes two table locks instead of three. Net time saved, FPS and GPU stability remain unmeasured. Neither candidate is installed. Green-screen attribution remains open.

## Submission timing and the copy queue

Saved diagnostics only. Times are ms per frame in complete GPU reporting windows, weighted by reported frame counts. The first three components partition the gap to rounding. **Copy** is a subset of sent, and **short** is a subset of copy. These windows cannot identify individual slow frames.

| Archive | GPU frames | Total gap | Before send | Same submission | Sent, awaiting start | Copy | Short |
|---|---:|---:|---:|---:|---:|---:|---:|
| Control | 3481 | 4.572 | 2.666 | 0.943 | 0.963 | 0.895 | 0.448 |
| NoDirect | 3576 | 4.033 | 2.186 | 0.943 | 0.905 | 0.837 | 0.406 |
| NoGpuUp | 3761 | 3.872 | 1.989 | 0.997 | 0.886 | 0.813 | 0.361 |
| NoCoalesce | 3451 | 5.079 | 3.133 | 0.922 | 1.024 | 0.953 | 0.505 |
| ObjDirect | 3040 | 6.241 | 3.804 | 1.362 | 1.076 | 0.934 | 0.456 |
| PiecesSplit | 3505 | 4.734 | 2.818 | 0.958 | 0.959 | 0.893 | 0.454 |
| PiecesFirst | 3891 | 4.632 | 2.741 | 0.964 | 0.927 | 0.869 | 0.444 |

In Control, 58.3% of the gap preceded the next send. [Queue timestamps](crates/larp-gpu/src/cardzones.rs#L805) mark a send before the host call, so the sent interval includes host queueing. The copy label records a preceding queue wait. It cannot measure DMA duration or how much time could be recovered.

The short group covers submissions sent less than 1 ms before the previous list ended or later. In Control these accounted for 1.22 of 10.00 copy-tagged gaps per frame but 50% of their time. Across the seven archives their time share ranged from 44% to 53%. Prioritize finding which preparation stage delayed those sends. The data cannot show that sending earlier is legal at any particular dependency.

Control's 110 complete copy reports averaged 17.88 lists, 17.88 signals, 10.64 new queue dependencies and 10.23 inserted waits per frame. These are simple means of rounded periodic rates because those lines omit frame counts. A queue wait orders GPU work. Its count gives no CPU stall duration.

## Slow frames under similar load

For each frame ≥42 ms, seek a faster frame below 42 ms within the same ride and route second. Require one host frame and zero recorded pipeline wait on both sides. Match heap copy bytes and mip copy regions within 20% of the slow value, allowing at least 2 MiB and 32 regions respectively. Use smallest summed normalized distance first without replacement. This exploratory filter matched 182 of 427 slow frames. Other work, including mip upload bytes and title command volume, can differ.

Mean slow minus matched peer in ms. CPU timers overlap and cannot be summed or equated with the GPU gaps.

| Archive | Matched / slow | Frame | Prep | Texture stage | Small send | Execute | Copy signal | Mip barrier recording |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Control | 17 / 41 | 9.50 | 2.25 | 1.02 | 0.14 | 0.12 | 0.12 | 0.001 |
| NoDirect | 17 / 37 | 11.22 | 4.43 | 1.27 | 1.23 | 0.04 | 0.05 | 0.012 |
| NoGpuUp | 18 / 40 | 10.46 | 4.91 | 0.93 | 3.20 | 0.07 | 0.08 | 0.006 |
| NoCoalesce | 30 / 60 | 10.86 | 3.71 | 1.51 | 1.79 | −0.002 | 0.05 | 0.021 |
| ObjDirect | 76 / 199 | 9.51 | 1.82 | 1.10 | 0.56 | 0.03 | 0.04 | 0.016 |
| PiecesSplit | 13 / 27 | 11.90 | 1.67 | 0.03 | 0.26 | 0.03 | 0.05 | 0.030 |
| PiecesFirst | 11 / 23 | 9.63 | 2.90 | 0.71 | 1.16 | 0.08 | 0.09 | 0.043 |

Control had zero recorded pipeline waits in 3,950 frames. The paired median prep difference was +1.776 ms. Within the texture stage, event draining averaged +0.668 ms even though the recorded event upload count was zero. [Texture draining](crates/larp-gpu/src/host.rs#L8406) can still retain unbound textures and remake descriptors. Mip uploads are a separate path. No individual timer explains the full frame difference.

## Source review and next measurements

1. **Submission preparation.** Separate event unbinds, mirrors and remakes, and count early and late heap drains individually. [SmallSend](crates/larp-gpu/src/host.rs#L11213) spans several operations. [Execute](crates/larp-gpu/src/host.rs#L11610) includes queue dependencies and grouped sends. Preserve the leading empty signal, repeated mark reuse and write boundaries in [group planning](crates/larp-gpu/src/host.rs#L17904).
2. **Copy queue.** [The planner](crates/larp-gpu/src/host/copy_stream.rs#L59) already bypasses span planning on ordered disjoint inputs. [Pending copies](crates/larp-gpu/src/host.rs#L8205) already batch within a submission. Count flushes by submission change, signal and tile wait. Associate each with its consumer and lead time. Keep the flush before a tile wait and the copy fence for internal submissions too. Allocators and buffers retire against that completion.
3. **Barriers.** Across 27,334 profiled warm frames the title counters recorded zero full globals and zero explicit sync waits. Control still averaged 661 title batches, 563 global entries and 103 widened entries per frame. [Widening](crates/larp-gpu/src/barriers.rs#L1122) protects indirect compute reads and is counted before merging. These counts and mip recording time cannot price GPU barriers. DRED was enabled, which prevents [barrier-only list folding](crates/larp-gpu/src/host.rs#L11186). Keep DRED and ordering intact. Count multi-entry allocations in [coalescing](crates/larp-gpu/src/barriers.rs#L1154) before considering scratch reuse.

## Reproduce offline

Run from the checkout with the archive root as the argument.

```powershell
python -B tools/pass11_offline.py 'E:\Archives\larp-amd-4.7.3 - Amit\profiles-7c'
python -B -m unittest discover -s tools -p 'test_*.py'
```

[The analyzer](tools/pass11_offline.py) reads 11 named archives, skips ride 1 and excludes the crashed TakeSplit session. It checks each archived executable directly because the diagnostic folders' text hash still names 8.4. [Ride checks](tools/compare_rides.py) verify timestamps, route, picture and frame counts. The historical 7G and Final84 rows above come from their separate archived results.

The first five diagnostics used `A2B8944C`. NoDirect, NoGpuUp and NoCoalesce successively disable heap direct writes, fed GPU upload and heap coalescing. The last switch differs from graphics helper batching. ObjDirect changes object writes against Control. Compare PiecesSplit and PiecesFirst only with each other on `5D3B8921`. Each diagnostic has only two warm rides and memory headroom varied. None measured 10C.

## Pass 11 offline implementation

**Offline build `F66E8AA8`.** The [Pass 11 package](dist/pass11/pass11-offline-F66E8AA8.zip) bundles the isolated release candidate built in `target/pass11/build`. Installed 8.4 at `E:\Archives\larp-amd-4.7.3 - Amit\bin\larp.exe` remains untouched (`FE719C73177FC8C875FB45FEB17FAD36CF97DA479AE274FB02F580533B07225A`), and no GPU benchmark was run.

| Pass 11 artifact | SHA-256 |
| --- | --- |
| ZIP (`pass11-offline-F66E8AA8.zip`) | `C9468FB453B8FB7C9F187EF5BDBBF776DE28F626674179E3B87BA4E74FA5CDF8` |
| Executable (`bin/larp.exe`) | `F66E8AA81304558C59112AE4F226C4550EEF996187ACDB860128D0ED58C15D41` |
| Symbols (`symbols/larp.pdb`) | `69243FF5BE16F98B2D9E3D2963667A951C8BEC25AF8639364E12B79808939398` |

**Changes implemented (copy ordering, fence signals, waits, barriers, and retirements preserved):**

- **Submission helper reuse ([`host.rs`](crates/larp-gpu/src/host.rs#L7333)):** Added thread-local `SUBMIT_HELPERS` (`PreludeSends::recycle`) to retain cleared helper `lists` and `mips_sent` allocations up to capacity 4,096 without holding COM references, moved `send_groups` `marks` to `SmallVec<[u64; 8]>`, and changed `lists.reserve` after `lists.clear()` to `lists.reserve(2 * runs.len())`.
- **Copy-planner buffer reuse & sorted-disjoint fast path ([`host.rs`](crates/larp-gpu/src/host.rs#L434), [`copy_stream.rs`](crates/larp-gpu/src/host/copy_stream.rs#L19)):** Added thread-local `COPY_SCRATCH` (`CopyScratch` storing `starts`, `active`, and `spans` up to `COPY_SCRATCH_LIMIT = 8192`) with `Plan::drop` returning `spans` capacity across preparations, plus a sorted-disjoint per-buffer fast path in `copy_spans`.
- **Opt-in submission/copy profiling ([`ride.rs`](crates/larp-gpu/src/ride.rs#L120), [`host.rs`](crates/larp-gpu/src/host.rs#L8221)):** Added `LARP_BENCH_PROFILE=submit` (`Mode::Submit`) separating texture event unbinds/mirrors/remakes (counts and microseconds), early vs late heap drains, copy planner path/timing, copy batch flush reasons (`Signal`, `Tiles`, `Scatter`, `Rollover`), copy fence check/wait counts, and `send_groups` executes/reused marks.

**Offline verification (after final code edit):**

- `.\tools\test_pass10_offline.ps1 -Pass11 -Release -StressRuns 10`: `41 passed; 0 failed` (`544 filtered out`) on run 1, plus `9` repeat runs (`3 passed; 0 failed` each on deferred view recording, pending pieces concurrent drains, and 1,024 randomized mixed copy plans).
- `.\tools\test_pass10_offline.ps1 -Pass11` (debug): `41 passed; 0 failed` (`544 filtered out`).
- `cargo check --offline --locked -p larp-gpu --features diagnostics --target-dir target/pass11/build`: exit `0`.
- `cargo test --offline --locked -p larp-shader -p larp-formats --target-dir target/pass11/build`: `larp-formats` `58 passed; 6 ignored` + `1 passed`; `larp-shader` `219 passed; 11 ignored` + `2` (`gfx10_decode`) + `4` (`scalar_scc`), `0 failed`.
- `python -B -m unittest discover -s tools -p 'test_*.py' -v`: `25 passed; 0 failed`.
