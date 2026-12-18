# RX 6750 XT and Ryzen 5 9600X optimisation review

17 December 2026 · [Worklist](todo.md) · [Run history](benchmark%20history.md#pass-83)

## Decision

8.4 (`FE719C73`, slow-graphics PSO prewarm ≤128 keys + `LARP_EXP_INDIRECT_DRAW_BUDGET=on`) remains deployed live with `35` verified slow keys seeded and `8.2` (`C8BCF7B0`), `7G` (`83768B81`), and `7E.1` (`A9CCE22E`) backups preserved. Matched A/B/B/A (`Final84_A/S/S2/A2`) eliminated waits on all 35 seeded keys across 6 rides (`0` seeded stalls vs `9882d869` 10 ms in `A`), while warm throughput remained at OS-budget parity (`35.065` vs `35.073` FPS). Unseen waits (e.g. `02b211c6` / pixel `5a85914b4dbf77fa`) now auto-append to `slow-graphics-pipelines.txt` in normal play.

**Pass 9A follow-up (`Diag9A`, `F416B9E5`):** All `14/14` built-in launcher presets (`25` state checks) and `launcher.ini` already have `hdr = 'on'`. Splitting `MipEncodeUs` in `host.rs` and comparing `27` operation-mix & route-second matched slow/faster pairs (`44.76` vs `35.86 ms`) showed `MipCopyRecordUs` (`CopyTextureRegion`) is `78–82%` of `MipEncodeUs` (`1.392 ms` out of `1.711 ms` on all slow frames), while `MipDetileRecordUs` (`0.058 ms`) and scratch/pool allocator misses (`0.00 / 1.15`) are minor and cannot explain the `+8.90 ms` divergence on busy frames. Instead, mix-matched spikes coincide with **`QueueIdleUs` (`+2.28 ms`)**, **`SmallSendUs` (`+2.06 ms`, `poolheap::send` / `copy_send` / `readback_up_send`)**, `+7.57 MB` fed-heap copies, and `between lists` copy-queue waits (`0.92–1.15 ms/frame`). On the GPU (`LARP_CARD_TIMES`), `"layer: mip handles' copies"` averages only `0.14–0.25 ms/frame`. Next performance steps shift to **`9B` (`-C target-cpu=znver5` vs generic)** and isolating `SmallSendUs` / copy-queue sync contention rather than micro-optimizing detile recording.

8.3 remains opt-in (`LARP_BATCH_DETILE=1`). The same-binary off/on/on/off comparison improved average FPS by 1.22% and reduced mean P99 by 1.03 ms. The 0.1% low fell in both pairs. In [the diagnostic runs](benchmark%20history.md#diagnostic-and-pressure-checks), scratch transitions fell 78.8% against the equivalent single-dispatch path, while CPU encoding time for high-traffic frames barely changed. Track pipeline wait outliers separately and retain the original draws, AMD lane reads and visual settings.

8.2 protects AMD pixel shader heap reads and completed six Reference rides across two launches. Keep 7G as the comparison build. The [paired sessions](benchmark%20history.md#completed-route-1-sessions) show variable performance, with the slower 8.2 session also recording more streaming refusals and higher preparation time. Prioritize measuring preparation, texture bursts and Present under comparable DXGI headroom. Check visual parity separately.

**Pass 9B (`znver5` vs generic, `0%` shader rebuild):** Built `target\znver5\release\larp.exe` (`0A390483`, all `58+1` formats, `538` GPU, `219+2+4` shader `--release` tests passing) against the identical generic build `F416B9E5`. Across a 4-session matched unprofiled Reference A/B/B/A (`Gen9B_A1` `33.430` → `Zen5_B1` `33.990` → `Zen5_B2` `33.180` → `Gen9B_A2` `34.025` FPS; `0.0` warm camera deviation), `znver5` did **not** carry a reproducible gain to frame times (`33.585` vs `33.728` FPS, `0.1%` low `17.445` vs `18.195`, P99 `42.682` vs `42.383 ms`, host `prep_ms` `5.148` vs `5.066 ms`). In paired `Diag9B` (`BENCH_PROFILE=1`), `Diag9B_Zen5` (`34.415` FPS, `Prep 4.794 ms`) tracked higher DXGI headroom (`890` vs `819 MiB`) and fewer refusals (`13,634` vs `25,311`) than `Diag9B_Gen` (`33.470` FPS). Per `7I-6`, retain the portable release (`FE719C73` live; `0A390483` kept separate in `target\znver5`).

## Local evidence

The 7G full profile `Diag7H` contains 3,965 frames across warm rides 2–3. The original analysis focused on seconds 26–31. Across the entire route, 24 of the 27 frames taking at least 42 ms were in the busiest 398 frames by mip operations (pooled 90th percentile, ≥352). This counts individual frames. The earlier 12/112 result counts seconds with a slow frame in a separate uninstrumented session.

For a second check, freeze the cutoff at ride 2's 90th percentile (≥346). Apply it without retuning to ride 3 and three earlier profiles. These are retrospective checks on the same route, with different builds or conditions. Keep their FPS scores separate.

| Profile | Slow / high-traffic frames | Slow / remaining frames |
|---|---:|---:|
| Diag7H ride 2, cutoff selection | 7 / 200 | 0 / 1,780 |
| Diag7H ride 3 | 18 / 210 | 2 / 1,775 |
| A, second ride | 12 / 214 | 7 / 1,710 |
| B, second ride | 15 / 200 | 2 / 1,690 |
| B2, second ride | 10 / 166 | 3 / 1,808 |

| Diag7H mean per frame | ≥42 ms (27) | <42 ms (3,938) |
|---|---:|---:|
| Mip operations | 892.7 | 142.2 |
| Detile dispatches | 62.8 | 9.3 |
| Mip encoding | 2.894 ms | 0.439 ms |
| Texture stage | 7.632 ms | 2.102 ms |
| CPU prep | 13.214 ms | 5.020 ms |
| Queue idle | 9.981 ms | 2.513 ms |
| Pipeline waits | 0 ms | 0.002 ms |

Timers overlap, queue work can cross frames and a busy scene may drive several counters together. Do not sum these deltas or claim a recoverable FPS amount. Even in ride 3, 192 of 210 high-traffic frames stayed under 42 ms.

**What separates similarly busy frames?** For each slow frame, select the nearest mip count among faster frames from the same ride within one route second and ±15% mip operations. This exploratory match covers 17 of 27 slow frames, using 16 distinct controls with one reused. The unmatched ten remain unexplained.

| Matched mean | Slow | Faster |
|---|---:|---:|
| Mip operations | 577.8 | 562.7 |
| Detile dispatches | 56.6 | 25.0 |
| Mip encoding | 2.018 ms | 1.877 ms |
| CPU prep | 11.081 ms | 8.196 ms |
| Queue idle | 8.983 ms | 4.838 ms |

Detile counts more than doubled while measured encoding differed by only 0.141 ms. First trace the time from mip preparation to actual submission, including detile readiness, copy dependencies, worker completion and queue gaps. Measure GPU detile time separately. A dispatch count alone cannot explain the queue gap. Repeat on a fresh profile before changing batching or synchronization.

Reproduce from the repository root with [mip_bursts.py](tools/mip_bursts.py). Select exact timestamps because older profiles can be copied into newer archives.

```powershell
$root = 'E:\Archives\larp-amd-4.7.3 - Amit\profiles-7c'
$p = "$root\Diag7H\data\benchmark\profiles"
python tools/mip_bursts.py "$p\2026-12-16_14-09-40.csv" "$p\2026-12-16_14-10-47.csv"
python tools/mip_bursts.py --ops 352 "$p\2026-12-16_14-09-40.csv" "$p\2026-12-16_14-10-47.csv"
python tools/mip_bursts.py --ops 346 "$root\A\data\benchmark\profiles\2026-12-15_18-20-24.csv" "$root\B\data\benchmark\profiles\2026-12-15_18-17-16.csv" "$root\B2\data\benchmark\profiles\2026-12-15_18-24-49.csv"
```

## Source audit

### Victory Bogdy

Review pins are [engine v2.4.0](https://git.gtahub.st/ByBogdy/victory-bogdy/src/tag/v2.4.0) (`c04aca8`) and [launcher 1.7.2](https://git.gtahub.st/ByBogdy/victory-bogdy/releases/tag/launcher-v1.7.2) (`d20262b`). The [published city comparison](https://git.gtahub.st/github/ByBogdy--victory-bogdy/releases) reports 27.2 → 28.5 FPS and 43.7 → 15.9 hitches/min. It used a 9060 XT, Ryzen 3600X and 1440p FSR with 2× generation, one short session per build. That result cannot rank these engines on the 6750 XT with FG off.

* [AMD defaults](https://git.gtahub.st/ByBogdy/victory-bogdy/src/tag/v2.4.0/scripts/ENV_AMD.ps1#L374-L408) and [translator scheduling](https://git.gtahub.st/ByBogdy/victory-bogdy/src/tag/v2.4.0/crates/bogdy-gpu/src/list/thin.rs) pair demand boosts with help for a blocking table rewrite. [Storage](https://git.gtahub.st/ByBogdy/victory-bogdy/src/tag/v2.4.0/crates/bogdy-hle/src/modules/dstorage.rs#L811-L840) checks for relief in short intervals up to 4 ms. Our combined 7I experiment changed several variables. Reuse the [slow-worker diagnostics](https://git.gtahub.st/ByBogdy/victory-bogdy/src/tag/v2.4.0/crates/bogdy-gpu/src/list/thin/slow.rs) first. Six recording workers and six translators are separate controls.
* [Compaction](https://git.gtahub.st/ByBogdy/victory-bogdy/src/tag/v2.4.0/crates/bogdy-gpu/src/mips/maintenance.rs) prepares placement away from submission and rechecks candidates before publishing. [Our worker](crates/larp-gpu/src/mips.rs) already exists. Measure retries, stale results, queue age and lock time before testing a retry cooldown. 8.1 permits a first oversized item to make progress, so 16 MiB is a soft budget.
* [Descriptor reuse](https://git.gtahub.st/ByBogdy/victory-bogdy/src/tag/v2.4.0/crates/bogdy-gpu/src/descriptor.rs) gives repeated ownerless views a second chance. Count capacity evictions and near-term recreations on revisits before changing our age policy. Keep descriptor generations and fence retention intact.

### LARP More Better

Reviewed [v0.6.2](https://git.gtahub.st/larp-more-better/larp-more-better/releases/tag/v0.6.2), [distribution manifest](https://git.gtahub.st/larp-more-better/larp-more-better/src/tag/v0.6.2/BUILD.txt) (`47542ccd`) and [corresponding Rust source archive](https://git.gtahub.st/larp-more-better/larp-more-better/releases/download/v0.6.2/larp-more-better-v0.6.2-source-a712fff.zip) (`a712fff`). Findings below refer to paths inside that archive. No third-party code was executed.

* `larp-gpu/src/cardmem.rs` uses consecutive over-budget samples and a cooldown (12 and 30 checks) to control cache trimming. `mips.rs` defers the trim outside mip work. Investigate sustained pressure in 1440p Play, where all three 7H variants reached level 4. Log same-sample DXGI use/budget, non-local usage, trimmed bytes, reloads and settled memory after revisits. Passing 10 GiB once cannot establish a leak. Keep the existing managed reserve and budget protections.
* `descriptor/host.rs` tests retrying late pages after fence history rolls over and discarding retries for overwritten or freed slots. Reproduce those tests locally before changing publication. A missing texture, a stale descriptor and a device removal need separate evidence.
* `larp-shader/src/emit/by_hash.rs` adds typed views for `eae3498e` and `b8f3f797` beyond [our classifier list](crates/larp-shader/src/emit/by_hash.rs#L377-L382). Check partially occupied shadow tile groups in `tests/shadow_tile_count.rs`. The extra single-wave LDS ordering in `emit/lower.rs` requires a Wave32 host path, group size ≤32, shared memory and no existing shader barriers. Check selected native versus replacement DXIL before testing. No evidence yet that either change fixes grainy car reflections.
* The [pack](https://git.gtahub.st/larp-more-better/larp-more-better/src/tag/v0.6.2/bin/shader-replace) contains all seven RT hashes our build retires. File presence alone does not prove execution. Keep our retirement rules. Avoid importing the pack or enabling global Wave32.
* [CPU selection](https://git.gtahub.st/larp-more-better/larp-more-better/src/tag/v0.6.2/bin/launch.ps1) offers `znver5`. Local `rustc --print target-cpus` identifies this 9600X as `znver5`. Test one machine-specific build against an otherwise identical generic release with separate targets. Measure CPU prep, mip encoding, frame times and any new shader or image differences. Leave the portable release available.

### Kelvaroq

The [test.46 source snapshot](https://github.com/bardaexe/Kelvaroq/tree/0f822deb59cb48ad24a742b59e55fc96d8da49e1/engine/crates/kelvaroq-gpu) and [second mirror](https://git.gtahub.st/recklessfish/kelvaroq/src/commit/d57b184b02399f0d632369c750c4ec4d1cc76343/engine/crates/kelvaroq-gpu) have the same GPU crate Git tree, `211e332b486be561ff9cfcac8738aeeff7840380`. This review covers that source, without running Kelvaroq. The [published dataset](https://github.com/bardaexe/Kelvaroq/tree/0f822deb59cb48ad24a742b59e55fc96d8da49e1/benchmarks) has 31 result files from test.14 through .45, with .21 absent. Across 2,372 benchmark records and 804 measured sessions, no GPU name identifies a 6750 XT. Two test.37 rows identify the 6750 GRE and two records lack GPU names. There is no matched test.46 FPS result here.

**Most promising idea for Play is measuring the cost of reclaiming memory.** Kelvaroq's [trim policy](https://github.com/bardaexe/Kelvaroq/blob/0f822deb59cb48ad24a742b59e55fc96d8da49e1/engine/crates/kelvaroq-gpu/src/memory/card_budget/trim/rules.rs) and [worker](https://github.com/bardaexe/Kelvaroq/blob/0f822deb59cb48ad24a742b59e55fc96d8da49e1/engine/crates/kelvaroq-gpu/src/memory/card_budget/trim.rs) vary idle time and release limits with pressure. The worker counts objects recreated within 30 seconds. When at least four come back and the count reaches a quarter of the releases in the tracking window, it doubles the idle threshold up to 8×. This extension is bypassed over budget. The [buffer path](https://github.com/bardaexe/Kelvaroq/blob/0f822deb59cb48ad24a742b59e55fc96d8da49e1/engine/crates/kelvaroq-gpu/src/memory/shadow.rs#L2757-L2815) excludes GPU-owned data and pending writes and rechecks identity, use and references before release. Our [idle cleanup](crates/larp-gpu/src/shadow.rs#L2141) already handles loose windows and documents a prior RDNA 2 fault with aggressive timing. Keep those protections.

Local evidence from `profiles-7c/<name>/logs/play.log` on 7G follows. Filter `card memory summary` lines to `level=4`. Take the `Copies` pool, `kept_mb` and `system_budget_mb − card_mb` from each individual line. The minimum below covers periodic summaries only. Faster telemetry can show worse peaks.

| 1440p profile | Level 4 summaries | Copies MiB | Kept mips MiB | Minimum headroom MiB |
|---|---:|---:|---:|---:|
| Pristine7H | 5 | 1,393–1,713 | 0–8 | 10 |
| Refined7H | 3 | 1,394–1,708 | 1–6 | 16 |
| Medium7H | 3 | 1,401–1,706 | 4–135 | 196 |

At 14:26:33 UTC Pristine used 9,737 MiB against a 9,747 MiB budget and 9,443 MiB target. Releasing all 5 MiB of kept mips would leave 289 MiB above target. The 1,713 MiB Copies pool includes live objects. This observation establishes neither reclaimable capacity nor a leak.

1. After 8.1 isolation, count reconstructible, idle and held bytes separately. Start with observation only. Sample usage, budget and effective frees together. Track actual existing releases by resource generation and record recreations within 30 seconds, re-uploaded bytes and wait time. Keep separate counts for compaction moves. Never estimate hypothetical frees from total pool size.
2. Only if enough eligible bytes exist, compare a bounded trim with and without reload feedback in the existing budget controller. Preserve holds and final graphics/copy fences. Use repeated free-roam loops with a stop and revisit, identical settings and comparable OS budgets. Require lower sustained excess and fewer reload stalls without worse P99, missing textures, visual changes or GPU faults. Keep the Route 1 throughput test separate.
3. [Direct reads](https://github.com/bardaexe/Kelvaroq/blob/0f822deb59cb48ad24a742b59e55fc96d8da49e1/engine/crates/kelvaroq-gpu/src/memory/hybrid/direct_reads.rs) are a second experiment only if cold, CPU-written copies remain significant. [Reclassification](https://github.com/bardaexe/Kelvaroq/blob/0f822deb59cb48ad24a742b59e55fc96d8da49e1/engine/crates/kelvaroq-gpu/src/memory/shadow.rs#L2637-L2702) considers objects of at least 64 KiB idle for 64 frames under pressure. The GPU can read eligible private RAM directly, with copy fallback. Our [heap direct writes](crates/larp-gpu/src/heapfeed/direct.rs) move data in the other direction. Check device support, lifetime and extra PCIe traffic first. No blanket VRAM-to-RAM migration.

**Lower priority.** Both [Kelvaroq staging](https://github.com/bardaexe/Kelvaroq/blob/0f822deb59cb48ad24a742b59e55fc96d8da49e1/engine/crates/kelvaroq-gpu/src/memory/staging.rs) and [local staging](crates/larp-gpu/src/staging.rs) already recycle 16 MiB upload arenas by submission completion. Both track 64 KiB pages. The distinct [128 × 512-byte ring](https://github.com/bardaexe/Kelvaroq/blob/0f822deb59cb48ad24a742b59e55fc96d8da49e1/engine/crates/kelvaroq-gpu/src/host/read_back_ring.rs) services [tiny texture readbacks](https://github.com/bardaexe/Kelvaroq/blob/0f822deb59cb48ad24a742b59e55fc96d8da49e1/engine/crates/kelvaroq-gpu/src/submission/list.rs#L1224-L1245), while [our equivalent](crates/larp-gpu/src/list.rs#L1617-L1646) requests a buffer backed by a heap when possible. Across the three Play logs, 145 of 146 host summaries reported ≤0.1 ms/frame copying back, maximum 0.2 ms. These rounded whole-session windows do not isolate allocation time or rare events. Count eligible requests and allocation stalls before building a ring.

**Launcher measurement.** Test.37 benchmark row 207 requested 2× FG but recorded applied FG off and zero generated FPS. Store requested and applied values separately with render size, output, route, cap, executable hash and exit status. Compare only sessions that applied the same settings.

### CNF and launcher

Our [Cargo workspace](Cargo.toml) already implements the core, HLE, GPU backend and shader compiler in Rust. The [CNF source mirror](https://git.gtahub.st/ajcorrea/CNF-larp) also lists Cargo crates, a C++17 toolchain and DXC. No timed evidence points to the launcher's language as a bottleneck. Retain WPF and measure the runtime.

Bogdy has stronger onboarding and [one-launch recovery](https://git.gtahub.st/ByBogdy/victory-bogdy/src/tag/launcher-v1.7.2/launcher/src-tauri/src/safemode.rs). Its [session reports](https://git.gtahub.st/ByBogdy/victory-bogdy/src/tag/launcher-v1.7.2/launcher/src-tauri/src/perf.rs) use five-second windows. Our launcher has finer Route 1 comparisons, separate Reference/Profile/Play, per-row caps, a Last run card, health checks and custom presets. The next useful addition is automatic attribution of results and failures to the exact executable, settings and session. Offer an explicit one-run known-good launch without modifying saves or silently reducing quality. Keep rendered and generated FPS separate.
