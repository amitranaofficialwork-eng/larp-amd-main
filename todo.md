# RX 6750 XT Optimisation Worklist & Pass #4

## Upstream Tracking Registry (Checked 18 December 2026)

| Project | Repo / Mirror | Latest Checked Pin | Focus / Relevance |
|---|---|---|---|
| **VODKA** | `skuza-oss/vodka` (`git.gtahub.st/skuza/vodka`) | `v0.7.7` (2026-12-17) | CPU/GPU submission hot paths, `COPY_SLAB_REUSE`, DirectStorage/XMA, LLVM PGO, shader cleanups |
| **VODKA-RDNA** | `VGLALALA/vodka-rdna` | `v1.4.2-pre.3` (2026-12-17) | AMD RDNA 2–4 stability, `<17 GiB` `jaxe` VRAM pack, worker autosaves, `cache-v06`, blotch/window fixes |
| **larp-more-better** | `larp-more-better/larp-more-better` (`git.gtahub.st/larp-more-better/larp-more-better`) | `v0.6.3` / `e605cbd` (2026-12-16) | `Start+Select` chord off, `cache-v06` packfiles, native `CS_SortRayTiles` / checkerboard RT sync |
| **larp-frontier** | `git.gtahub.st/cuddlyblanket/larp-frontier` | `larp-more-better` upstream base | Upstream compiler/engine changes feeding LMB |
| **Victory Bogdy** | `git.gtahub.st/ByBogdy/victory-bogdy` (`github/ByBogdy--victory-bogdy`) | `v2.4.0` / `launcher-v1.7.2` | Worker compaction, slow-worker telemetry, launcher safemode |
| **Kelvaroq** | `bardaexe/Kelvaroq` (`git.gtahub.st/recklessfish/kelvaroq`) | `test.46` (`211e332`) | Reload-aware idle memory trim & readback ring |
| **CNF-KittyGasm** | `git.gtahub.st/ajcorrea/CNF-larp` | Source mirror | Slab slack, ray-tracing barriers/lifetimes, C++17 DXC toolchain |
| **larp-amd / LarpCity** | `iceboerg00/larp-amd` (`amd-4.7.3`–`4.7.4`), `larpcity/larp`, `jaxe`, `wizard369op/wizardslop`, `VIrage-bench/VIrage` | `amd-4.7.4` / `v1.4-rc.1` / `VIrage v0.7.0` | RDNA 2 heap/quad workarounds, root SRVs (`#6874`), native `1080p` lines (`#6803`), memory patches, benchmark tracks |

## Pass 12 · RDNA 2 Crash Closure & Selected Upstream Carry-Overs (18 December 2026)

- [x] **Systematic RDNA 2 non-pixel `waveReadLaneFirst` guard (`2E898C11`) & Taskbar `Exit-VramSaver` fix:** Guarded provably wave-uniform divergent non-pixel heap handles (`lower.rs`, `shader.rs`, `key.rs` v2; `9,686` shaders including vertex `5d81780e36bf1a03`), added `0x3e7c51f5a390d0f0` to `RDNA2`, and verified **`16,022 / 16,022` D3D12 PSOs** (`0` failures / `0` `amdxc64` crashes), `219` `larp-shader` tests, `550` `larp-gpu` tests, and `25` preset checks. Left `!is_wu` unmarked because `NonUniformResourceIndex` on non-wave-uniform indices triggers `amdxc64.dll+0xd5ae70` (`0xc0000005`) on ~45 compute/vertex PSOs. Fixed `launch2.ps1` / `launcher.ini` (`vram_saver_explorer = off`) to prevent `0x05B4` taskbar hangs.
- [ ] **P0 · Upstream CPU & GPU Submission Fast Paths (`skuza-oss/vodka v0.7.7`, `0%` shader rebuild):** Port `StagedMemo` + per-list `table_const_raw_srv` / `fed_table_srv_cache`, `FlatBundleCache` / `BundleRecordCache`, surgical static Root Signature 1.1 `Sent` invalidation, short-circuit empty thin command lists + lazy `spare_list` recycling, batched texture descriptor remakes (`remake_batch` skipping `Hold::Unchanged`), single-flush `CopyBatch`, lock-free `mips::sent`, and SplitMix64 texture-reader sharding (`ending3729` / `vodka-rdna #99`).
- [ ] **P0 · Upstream VRAM, Copy Slabs & 12 GB Headroom (`vodka v0.7.7` + `vodka-rdna v1.4.2 #233/#213/#260/#249`, `0%` shader rebuild):** Port `LARP_COPY_SLAB_REUSE` (`4 MiB` free-list copy slabs + GPU zero-on-reuse), `SetResidencyPriority` (`LARP_RESIDENCY_PRIORITY`: evict streamed textures/upload before render targets), `LARP_PACK_COPIES` (4 small copies/heap on `<17 GiB` AMD), earlier heap compaction (`192 MiB` slack) + `LARP_PAGING_SHED` (`50 ms` heartbeat), `LARP_TRIM_LIST_BUFFERS`, `LARP_GROW_COUNTS_COPIES`, strip-based BCPack decode, stale RT table retirement (`#2892`), and fast aligned geometry release (`#2844`).
- [ ] **P0 · Worker Autosaves, Contention & Menu-Blotch Stability (`vodka-rdna v1.4.2-pre.3 #243/#271/#204/#256/#259` + `LMB v0.6.2`, `0%` shader rebuild):** Move autosave writes off the game thread (`#243`, removing `300–1400 ms` hitches); port `LARP_RT_HOLD_FRAMES` post-load-only RT hold (`#271`, preventing post-menu/Alt+Tab colour blotches & shadow loss); widen descriptor lock stripes + `LARP_DESCRIPTOR_PARK` (`#204`); skip double prewarm + cap warm-start preloads at `0.6x` budget; turn `Start+Select` menu chord off by default (`LARP_OVERLAY_PAD_CHORD`, `LMB v0.6.2` Pause/Map input-lag fix).
- [ ] **P1 · Packfile Cache (`cache-v06`, `vodka-rdna v1.4.2 #217` / `LMB v0.6.0`), DirectStorage ZLIB Disk Cache & XMA Audio (`vodka v0.7.7 #2826/#1020`, `0%` shader rebuild):** Replace loose shader/PSO files with `shaders.data/.index` + `blobs.data/.index` packfiles; add persistent ZLIB disk cache + uninitialized `libdeflate` buffers; port XMA 64-bit bit reservoir / AVX2+FMA DSP.
- [ ] **P1 · LLVM PGO Release Build (`vodka v0.7.7`) & Safe Shader/Visual Parity Passes (`1`-time rebuild, verify on RX 6750 XT):** Evaluate LLVM PGO on `larp.exe` (`0%` shader rebuild); verify & re-enable `simplify_legacy_muls` (`#2511`), `dedup_discards` (`#2512`), `vodka #2585` water dark strips, `#2571` sun-tile guard, `#2573` window-glass Wave32 lane fix, `vodka-rdna #164` empty-join skip, and LMB's native RT/shadow sync fixes (`559d9f0184e15fe3`, `a1bf269d5b19f025`) to retire legacy `.dxil` overrides where safe.
- [ ] **Explicitly Excluded / Not Carrying Over:** NVIDIA-only `LateWarp` & BLAS compaction (`ka1qux`), RX 9000 `LARP_RAYREGEN` / RDNA 4 paths, `Auto -> XeSS FG` (we keep FG off), `LMB` `LARP_TILED_SHADOWS=stripped` & default `tree_tessellation_enabled=off` (violates visual parity rule).

## Pass 11 · Offline analysis & CPU submission/copy optimization · 17 December 2026

- [x] [Review archived submission gaps, copy waits and barriers](pass11-offline.md). Keep live 8.4 unchanged. The largest measured gap preceded submission.
- [x] [Implement offline CPU submission helper reuse, copy-planner scratch reuse, and `LARP_BENCH_PROFILE=submit` breakdown](pass11-offline.md#pass-11-offline-implementation) (`SUBMIT_HELPERS`, `SmallVec` group marks, `COPY_SCRATCH` + sorted-disjoint `copy_spans` fast path, and event unbind/mirror/remake, early/late drain, copy-flush reason, and fence check telemetry). Isolated release build `F66E8AA8` packaged in [`dist/pass11`](dist/pass11/pass11-offline-F66E8AA8.zip) (`41/41` CPU release + `10` stress runs, `41/41` CPU debug, `larp-shader`/`larp-formats`, `25/25` Python offline tests passing; `544` GPU/unselected `larp-gpu` tests and `17` ignored shader/format tests excluded). Queue waits, barriers, and resource retirement remain preserved; GPU validation stays paused and live 8.4 (`FE719C73`) untouched.

## Pass 10 · GPU timeout · 17 December 2026

- [x] [10A offline review and rollback](pass10-offline.md). Built isolated release `79942C39`, guarded synchronous completion, passed 28 CPU tests in each profile and 40 stress runs. Verified the 8.4 rollback by extraction. Keep `FE719C73` installed.
- [x] [10C source analysis](pass10-offline.md#pass-10c-findings). Include empty drains in `PiecesTakeUs`. The historical counters do not identify the lock holder.
- [x] [10C offline candidate](pass10-offline.md#pass-10c-implementation). Track holds by operation, combine upload reservation and cutting, preserve outstanding reservations across drains and skip the diagnostics overlap scan in release.
- [ ] After separate permission for GPU validation, measure `PiecesTakeLockUs` and upload wait counts. Check the new holder profile before moving GPU allocations outside `pieces::STATE`. Keep the late drain and generation checks.
- [x] [Archive the failed Diag10_TakeSplit ride](benchmark%20history.md#pass-10--green-screen-during-diag10_takesplit--17-december-2026). Keep `4637664B` out of the launcher. Leave `FE719C73` installed. No automatic reruns following the system-wide green screen.
- [x] Recover the truncated `host.rs` and verify with `cargo check`, nine focused Rust tests and 17 Python tests. The reconstructed pieces ordering and timing blocks still need review against the original source if available.
- [x] [Reproduce and repair deferred view lifetime](benchmark%20history.md#offline-lifetime-audit--17-december-2026). Pin resources at recording, use the same allocation for the view and list hold, and check host identity on repeated binds. Audit the queue retirement, RT slab and compaction paths. Add generation IDs to named title textures and clear markers.
- [ ] Incident attribution remains open. The old log cannot link a specific released allocation to the stopped clear. Keep GPU runs paused. If hardware validation is later requested, compare the clear IDs with any DRED entries and check color/depth output, reflections, HDR, lows and memory headroom before considering deployment.

## Pass 9B · 17 December 2026

- [x] **7I-6 / 9B (`-C target-cpu=znver5` vs generic, same source, `0%` shader rebuild).** Built and ran `--release` tests in separate `--target-dir target\znver5` (`0A390483...`, `58+1` `larp-formats`, `538` `larp-gpu`, `219+2+4` `larp-shader` tests passing) vs generic `F416B9E5...`. In matched Reference A/B/B/A ([Pass 9B](benchmark%20history.md#pass-9b)), `znver5` failed to show a reproducible improvement (`33.585` vs `33.728` warm FPS, `21.715` vs `21.905` 1% low, `17.445` vs `18.195` 0.1% low, `42.682` vs `42.383 ms` P99, `5.148` vs `5.066 ms` `prep_ms`); profiled `Diag9B_Zen5` (`Prep 4.794 ms`) vs `Diag9B_Gen` (`5.048 ms`) tracked an `+71 MiB` DXGI headroom variance (`890` vs `819 MiB`). **Rejected replacing portable release;** keep `FE719C73` live and `target\znver5` separate.

## Pass 9A · 17 December 2026

- [x] **HDR preset verification.** Verified all 14 built-in presets in [`launcher2.ps1`](file:///E:/Archives/larp-amd-4.7.3%20-%20Amit/bin/launcher2.ps1) and [`launcher.ini`](file:///E:/Archives/larp-amd-4.7.3%20-%20Amit/launcher.ini) already have `hdr = 'on'` (`25` preset state checks passed). No `custom-presets.json` present.
- [x] **Mip-encoding split & `Diag9A` bottleneck isolation ([host.rs](crates/larp-gpu/src/host.rs#L8680), [ride.rs](crates/larp-gpu/src/ride.rs#L74), [mips.rs](crates/larp-gpu/src/mips.rs#L685), [detile_gpu.rs](crates/larp-gpu/src/detile_gpu.rs#L172), [tools/mip_bursts.py](tools/mip_bursts.py)).** Added zero-overhead opt-in `LARP_BENCH_PROFILE` breakdown (`MipDetileRecordUs`, `MipCopyRecordUs`, `MipBarrierRecordUs`, `MipSubmitUs`, `MipUploadOps`/`GpuUploadOps`/`CopyOps`/`CopyRegions`, `MipUploadBytes`/`GpuUploadBytes`/`CopyBytes`, `MipUniqueUploads`, `MipReadPoolMisses`, `MipDetileScratchMisses`, `MipDetileUploadMisses`) plus `tools/mip_bursts.py --split` mix-matching.
- [x] **Pass 9A finding (`Diag9A` `F416B9E5...`, `0` shader rebuilds).** On `40` slow frames (`44.92 ms`), `CopyTextureRegion` recording (`MipCopyRecordUs = 1.392 ms` across `1,302` regions) is `81.4%` of `MipEncodeUs` (`1.711 ms`), while `MipDetileRecordUs` is only `0.058 ms`. Across `27` operation-mix & route-second matched pairs (`mix_slow 44.76 ms` vs `mix_faster 35.86 ms`), mip encoding differs by only `+0.156 ms` and scratch/pool misses are near-zero (`0.00 / 1.15`); the `+8.90 ms` gap is dominated by **`QueueIdleUs` (`+2.28 ms`, `7.07` vs `4.79 ms`)** and **`SmallSendUs` (`+2.06 ms`, `4.15` vs `2.09 ms`)** alongside `+7.57 MB` fed-heap copies and `between lists` copy-queue stalls (`0.92–1.15 ms` GPU idle behind copy-queue waits; `0.11–0.45%` `LARP_HEAP_DIRECT` in-place hit rate). On GPU (`LARP_CARD_TIMES`), `"layer: mip handles' copies"` averages only `0.14–0.25 ms/frame`. Keep `FE719C73` deployed live; next targets are Pass 9B (`znver5` vs generic CPU prep/small_send throughput) and reducing `small_send`/copy-queue contention.

## Pass 8.4 · 17 December 2026

- [x] Attribute blocking waits to exact graphics keys. [Reproduced a similar 74.79 ms hitch](benchmark%20history.md#pass-84) on `c3219aa7a1a2ba1706b9cdb809683a44`. The 8.3 logs lack the original 57.4 ms wait's key. Trace demand time, creation duration, cached driver call, completion and overlapping waiters with `LARP_PSO_TRACE=1`. Rank logs with `tools/pso_waits.py` (fixed ANSI escape stripping for `Launch2` redirected logs).
- [x] Retain up to 128 distinct slow keys from successful graphics waits ≥8 ms, validate via matched A/B/B/A (`Final84_A`/`S`/`S2`/`A2`), and deploy `FE719C73` live with 35 seeded keys (`8.2`/`7G`/`7E.1` backups preserved). Zero waits across all 6 `S`/`S2` rides on seeded keys; steady-state Route 1 FPS unchanged within DXGI headroom (`35.065` vs `35.073`).
- [ ] Follow up on unseen first-encounter slow PSOs (`02b211c6` / pixel `5a85914b4dbf77fa`) after normal gameplay auto-populates `slow-graphics-pipelines.txt`, and on 64+ ms frames with zero pipeline waits (split queue starvation, streaming and Present using matched DXGI budgets).

## Pass 8.3 · 17 December 2026

- [x] Group independent GPU detile writes per list under `LARP_BATCH_DETILE=1`. Keep the original path by default. Add scratch transition telemetry, GPU readback coverage and `tools/mip_bursts.py --scratch`. [Results from 24 rides](benchmark%20history.md#pass-83) include paired Reference sessions, two diagnostic sessions and a separate constrained-budget pair.
- [x] Preserve 8.2 on the live installation. Batching gained 0.43 average FPS and cut 42 ms+ seconds from 29 to 17 of 224. Both Reference pairs lost 0.1% low. Avoid promoting based on barrier counts or one pressure pair.
- [x] See 8.4 for wait attribution. The two earlier aggregate measurements cannot resolve identity. Investigate Present separately if the 97 ms event returns.
- [ ] Run the strict D3D12 debug-layer test when the missing or mismatched SDK component is available. Verify temporal parity in free roam before promoting the switch.

## Pass 8.2 · 17 December 2026

- [x] Preserve separate lane reads on protected AMD shaders. Cover both protected and ordinary handle reuse with tests. Include all three diagnostic toggles in shader and pipeline cache identities. Keep the global RT barrier and visual settings.
- [x] Installed `C8BCF7B0` after two independent three-ride Reference sessions and two matched 7G controls. [All results and preliminary failures](benchmark%20history.md#pass-82). 8.2 trailed 7G by 3.39% across warm rides. Retain 7G as performance baseline.
- [x] Profile submission preparation, streaming pressure and `no_room` in 8.3. Preserved `Ref82_B`. The low OS headroom and 97 ms Present stall did not recur. Follow-up above.


> **Hardware Profile:** AMD Radeon RX 6750 XT (`1002:73df`, RDNA 2 `gfx1031`, 12 GB VRAM) · Ryzen 5 9600X · 32 GB DDR5 (4800 MT/s reported in the 8.1 log) · Windows 11 26H2 · Xbox Series X `1.0.2.1` (`1920x1080` output, TAAU)
> **Rule:** Strict **1:1 console visual parity** — no dropped effects, no shortened RT rays, no destructive upscaling.
> **Benchmark baseline** — Run 5A defaults, Wave64, Game Default TAAU, frame generation off. Leave `LARP_ROOT_SRV` and `LARP_KEEP_SRV_LAYOUT` unset. Run 5B lost 2.6% warm FPS. Keep the layout override off for FSR 2× FG (`vodka-rdna #128`). Runs 5A and 5B reported 4800 MT/s RAM.

## Pass #8 / 8.1 — 2026-12-16 (Verified `7G` backup `larp.pass7G-83768B81.exe.bak`)

- [x] **8A · Experimental `legacy_mul` unwrapping, `discard` dedup & `waveReadLaneFirst` CSE ([opt.rs](crates/larp-shader/src/emit/bitcode/opt.rs), offline DXIL counts only, runtime equivalence unverified):**
  - Added `simplify_legacy_muls()` (strict-output-only invariance cone `strict_output_cone`, `non_neg_finite`/`non_zero_finite` checks, `-0.0`/`NaN`-safe consumer traversal across `Saturate`/`FMax(>0)`/`FMin(<0)`/`FMad`/`FAdd`/`FSub`/`Mul`/`Cmp`, plus half-guard collapse), `dedup_discards()`, and `dedup_wave_read_lane_first()` (intra-block pre-`discard` reuse + dominating wave-uniform reuse exposing duplicate `createHandleFromHeap` + `annotateHandle` lookups to `merge()`).
  - Offline `dxc.exe -dumpbin` + `dump_translations_for_an_amd_host` (`11/11` hot shaders validated with exit `0`): `35dff73759428365.ps` `heap 250->134` (`-116`, `176,325 -> 169,165` B), `b37565055f2f7d3b.ps` `heap 155->101` (`-54`, `119,948 -> 116,704` B), `c10e7d95d8266d2a.ps` `heap 33->21` (`-12`), `191ecaed66eea3b1.cs` `fmin36 578->483` (`-95`), `a53a7977fe762268.cs` `fmin36 2,186->2,094` (`-92`).
- [x] **8B / 8.1 · Reverted scoped RT barrier and retained paced publication. See 8.2 for the follow-up.**
  - Pass 8 (`DC56A0B3`) failed at world entry with a GPU page fault near an RT build. The 8.1 recurrence after reverting the barrier contradicts the earlier single-cause diagnosis. See [both traces](benchmark%20history.md#pass-81-recheck).
  - **Pass 8.1 change:** Restored global `uav_barrier()` in `rt::give_sizes` ([rt.rs](crates/larp-gpu/src/rt.rs#L4305-L4356)) while retaining `PUBLISH_MAX_TEXTURES_PER_FRAME = 8` / `PUBLISH_MAX_BYTES_PER_FRAME = 16 MiB` FIFO pacing (`take_ready_within_budget`) around isolated `7I-1` `publish_ready_in` bursts ([mips.rs](crates/larp-gpu/src/mips.rs)).
- [ ] **If the GPU fault returns**, save DRED and loaded shader/PSO hashes, RT input, scratch and output ranges and outstanding fences. Use isolated profiles and compare compaction publication and individual shader passes one at a time. Never clear the user's cache. The exact failing GPU instruction is still unconfirmed.
- [ ] **Validation for every candidate.** First require repeated clean world entry. Then alternate matched Reference A/B/B/A sessions, Route 1 × 3, 60 cap, FG off. Separate ride 1 and flag pipeline waits. Preserve binary hash, settings, cache state, camera drift and DXGI budget. Compare warm-session FPS, both lows, P99 and slow-frame counts against repeat-control variation. Reject crashes, missing effects or repeatable tail regressions. Measure instrumented sessions separately. Use normal free roam for visual and memory checks.

## Pass #7 — 2026-12-15 / 2026-12-16

- [x] **7A mip uploads.** Preserve compatible copy-source reads, reuse detile bindings and add optional timing and transition counters. Deployed with the 6E backup. See [benchmark history](benchmark%20history.md).
- [x] **Measure 7A.** Warm 36.13 FPS, 24.585 / 21.855 lows, 38.292 ms P99. In seconds 26–31, 4/12 complete warm seconds had a maximum ≥42 ms, down from 7/12. Retain as control.
- [ ] **Gameplay.** Test presentation separately from shadows and streaming during the free-roam check below. See [preset and release review](pass7-review.md).
- [x] **7B integration.** 4.7.4 source backport, VSync, sparse geometry slabs, bounded GPU heap retirement, adaptive unused mip cache, one managed streaming budget writer and peak DXGI telemetry. Preserve the custom launcher and Benchmark Baseline.
- [x] **Verify 7B performance.** Warm 34.495 FPS versus 36.13 on 7A. The repeat gave 34.515 FPS. See [benchmark history](benchmark%20history.md).
- [x] **7C profiling and preset checks.** Compare GPU zones, frame CSVs, normal priority, deferred lists off and two APU workers. Keep six above-normal translators and four audio workers. X Clarity reached 29.98 FPS warm at the 30 cap. See [the preset guide](pass7-review.md).
- [x] **7D / 7E / 7E.1.** Investigated 7D `X Clarity` DRED `0x887A0006` (`0x44992c000`), scrubbed dynamic texture SRVs in `descriptor/host.rs`, added DRED compaction move labels & widened per-list shadow/texture caches (`Ref7E1` warm `35.670 FPS`, `24.015 / 21.165` lows, `39.0995 ms` P99). Preserved verified `7E.1` (`A9CCE22E...`) as baseline & rollback.
- [x] **7F Priority 1 & Priority 2 implementation (`A4CD2653...`, `0%` shader cache rebuild).** Fixed `slotfree::finish_send` ordering (`WAITING.remove` before `slot_returning`/`view_slot_returning`, still before `push(slot)`), ported VODKA `PR #2414` (`descriptor::forget` -> `stage::retire_released`), and added non-consuming refusal decomposition + `GrowthReason` + mip-completion latency telemetry (`pager.rs`, `mips.rs`, `cardmem.rs`). Verified `1,087` lib tests + `3` D3D12 tests + `5` Python tests passing.
- [x] **7F validation & refusal diagnosis (`Ref7F`).** `Route 1 x 3` on `A4CD2653...` proved `100%` of `331,452` refusals were pure `budget` refusals (`room_* = 0`, `spin_waits = 0`, `mip_aborted = 0`, `no_room = 0`) caused by `auto::managed` subtracting a redundant `512 MiB` reserve on top of `Figures::target()`'s `~308 MiB` DXGI margin (`blocked_reserve_512m` across `334` frames while `headroom_mb = 263–497 MiB`). Warm mean `35.150 FPS`, `22.210 / 16.260` lows, `40.590 ms` P99.
- [x] **7G implementation & validation (`83768B81...`, `0%` shader cache rebuild, `Ref7G`):** Lowered `auto::managed` reserve from `512` to `MANAGED_RESERVE = 128 MiB` (`pager.rs`, `cardmem.rs`) and rebuilt `launcher2.ps1` presets (`Pristine`/`Refined` tiers, `FG=off`, `vignette=off`, `motion_blur=off`, `ANISOTROPY=16`, per-row `Lock 30 FPS` toggle via `EVEN_PACING=1`). **`Ref7G` (`Route 1 × 3`):** cut total refusals **`97.8%` (`331,452 -> 7,405`)**, kept `level = 0` (`0` pressure transitions vs `6` to `level 4`), grew `pool_budget_mb` up to `3,888 MiB`, and improved warm `Route 1` to **`36.010 FPS`** (`23.915 / 21.305` lows, `39.076 ms` P99, `12/112` `>=42 ms` seconds) vs `Ref7F` (`35.150 FPS`, `22.210 / 16.260`, `40.590 ms`, `20/112`) and `Ref7E1` (`35.670 FPS`, `24.015 / 21.165`, `39.0995 ms`).
- [ ] **Gameplay stability on 7G.** No mission replay. During normal free roam, use fast driving, a dense district, a stop and a revisit. Compare card memory against the changing DXGI budget and the settled footprint over repeated loops. Check moving reflections, wet surfaces, audio, VSync and any device faults. Keep this independent of Route 1 throughput.
- [x] **7H diagnosis and CPU experiment.** See [Pass 7H](benchmark%20history.md#pass-7h). Full command profile on 7G showed no promoted constant copies. Leave `LARP_SCOPED_BARRIERS` unset. Matched control beat the candidate on lows and P99. Preserve the candidate as a patch only. Keep 7G installed.
- [x] **7H preset comparison.** X Refined 1440p Balanced had the strongest lows of the three tested variants. Medium reflections are optional. Keep Reference and both GPU Profile rows separate from Play measurements. All tests ran with the 60 cap and FG off.
- [ ] **Play memory pressure.** All three 1440p variants reached level 4. Track current DXGI budget, local and non-local usage, texture and copy allocation peaks, reloads and settled footprint on repeat visits. Use the [Kelvaroq audit](pass8-review.md#kelvaroq) to measure idle, reconstructible and held copy bytes, actual frees, 30-second recreations and re-upload stalls before changing policy. If material, test bounded deferred trimming outside the mip lock with reload feedback in the existing budget controller. Keep direct GPU reads of cold CPU memory as a separate later trial. Do not shorten loose-window lifetimes. Keep texture quality, lifetime holds and managed reserve intact.
- [x] **First performance investigation (Pass 9A).** See [Pass 9A](benchmark%20history.md#pass-9a). Split `MipEncodeUs` in [host.rs](crates/larp-gpu/src/host.rs#L8680) (`CopyTextureRegion` `81.4%`, barriers `12.4%`, detile compute record `3.4%`), `Close`/submit (`MipSubmitUs`), byte volumes, unique upload buffers (`buffers.len()`), and read-pool/detile scratch misses. Proved allocator misses and detile recording do not explain `mix_slow` vs `mix_faster` (`+8.90 ms`); primary divergence is `QueueIdleUs` (`+2.28 ms`) + `SmallSendUs` (`+2.06 ms`) + `PrepUs` (`+2.40 ms` total) with `0.92–1.15 ms` GPU stalls behind copy-queue waits (`between lists`). Profile `small_send` (`poolheap::send` / `copy_send` / `readback_up_send`), `LARP_HEAP_DIRECT=1` `0.11–0.45%` hit rate, BVH, and `9B` `znver5` next.

### Pass #7I Backlog — Burst Hitches & Victory Bogdy V2.4.0 Audit (`0%` Cache Rebuild)
See the [17 December audit](pass8-review.md) for engine v2.4.0, verified launcher tag 1.7.2, More Better 0.6.2 and CNF. Existing 7G work includes slot retirement, 16 MiB geometry slabs, asynchronous heap teardown and 16× AF. Keep Wave64. The combined Ref7I trial cannot isolate individual effects.

- [x] **7I-1 · Background Texture Compaction Worker ([mips.rs](crates/larp-gpu/src/mips.rs), `0%` cache rebuild):** Moved destination placement (`texheap::relocate` -> `D3D12MA::CreatePlacedResource`) onto dedicated `THREAD_PRIORITY_BELOW_NORMAL` background worker `larp-mip-compact` outside `MIPS`, publishing completed placements back on `submission()` only after atomic handle + store re-validation (`LARP_COMPACT_TEXTURES=worker|sync|always|0`). Needs isolated A/B vs `7G` (`Ref7I` combined run regressed with `7I-2`/`7I-3`).
- [x] **7I-2 · Refusal yield trial.** Ref7I logged 4,702 spin waits and 27,195 budget refusals in one 3.99 s window. Keep parking on by default. `LARP_REFUSAL_PARK=0` remains experimental.
- [x] **7I-3 · Priority and decode yield trial.** Combined Ref7I lost 1.56 FPS warm to Ref7G. Translator contention is a hypothesis. Leave `LARP_THIN_BOOST` and `LARP_DSTORAGE_YIELD_US` unset with default +1 translators.
- [x] **7I-4 · Launcher QoL Upgrades ([launcher2.ps1](file:///E:/Archives/larp-amd-4.7.3%20-%20Amit/bin/launcher2.ps1)):** Retained live (`Last run` card, `System & files`, `Maintenance -> Health check`, `Custom presets` Save/Delete).
- [ ] **7I-1 validation and recording workers.** After stability, compare sync vs worker compaction with the same compiler. Measure stale placements, retries, publish backlog and lock time before testing shorter slices. Separately test `LARP_SUBRENDER_WORKERS=6` vs 8 with translator count fixed. Add Bogdy-style slow-worker CPU/wall and table rewrite timings before another priority experiment.
- [ ] **7I-5 · Launcher follow-up.** Link Last run to executable hash, preset, requested vs applied rendering resolution, output, FG and cap, exit status and its own ride timestamps. A failed launch must never inherit prior FPS. Offer one-run known-good recovery without touching saves or persisted quality.
- [x] **7I-6 · CPU codegen (Pass 9B rejected promotion).** Compared generic (`F416B9E5`) vs `-C target-cpu=znver5` (`0A390483`) in matched A/B/B/A + `Diag9B` (`Prep`/`MipEncode`). No reproducible frame-time or `prep_ms` gain (`33.585` vs `33.728` FPS); portable release retained.
- [ ] **7I-7 · Late texture availability.** Test bindless publication after fence history rollover and cancellation on slot reuse/free. Measure ownerless-view churn at capacity before changing eviction. See [More Better and Bogdy](pass8-review.md#source-audit).
- [ ] **Separate visual experiment, shader rebuild possible.** Verify selected shaders, typed raster views and partially occupied shadow tiles under TAAU and FSR. Test moving reflections and wet surfaces separately. Preserve the seven RT retirements. Skip Wave32-only changes on the Wave64 control.

## Pass #6 — 2026-12-15

- [x] **Repair the opt-in direct path.** Use the mapped pointer only with an idle submission and no pending stripe. Keep initial fill and unsafe writes queued. Serialize feed access in direct mode. Both experimental paths default off.
- [x] **Instrument transfers.** `BENCH_PROFILE=heap` records early/late drains, copy signals, tiles, mip stages, direct coverage, scatter eligibility and fallback counts. Separate scatter from warm pipeline identity. Verify mixed overlapping writes by GPU readback.
- [x] **6A control.** Archived log and profiles. Warm 35.66 FPS, 22.225 / 19.205 lows and 41.482 ms P99. 5,287 eligible batches across 80.9% of warm frames. See [benchmark history](benchmark%20history.md).
- [x] **Prepare 6B.** Added only `HEAP_SCATTER=1` and verified the 6A launcher backup. Direct stays off.
- [x] **Measure 6B.** All 5,206 eligible warm batches dispatched, covering 34.01% of recorded heap bytes. Warm 36.245 FPS, 23.035 / 21.075 lows, P99 41.3965 ms. See [benchmark history](benchmark%20history.md).
- [x] **6C direct only.** Warm 35.53 FPS, 23.83 / 21.33 lows and 39.5335 ms P99. Direct handled 11.21 GB across 3,123 warm frames. 5,719 queued batches remained eligible for scatter.
- [x] **6D combined.** Both paths handled bytes in 2,711 warm frames. 34.775 FPS, 23.395 / 20.095 lows and 39.5905 ms P99. 6C led on pacing and 6B on average FPS.
- [x] **6E direct only, profiling off.** Warm 35.77 FPS, 23.64 / 20.79 lows, 39.1555 ms P99. Keep as the pacing baseline. 6B still leads average FPS with profiling enabled.
- [ ] **Check first-ride camera discrepancy.** Both 6D and 6E started at zero and recorded a maximum of about 3,916 m in ride 1 only. Log when the offset first changes alongside game time and elapsed time. Compare rides 2–3 separately.
- [ ] **Visual verification.** Inspect moving reflections, glass, wet roads and rain against the reference. The benchmark graph cannot confirm rendering quality.
- [ ] **Pass #7 streaming investigation.** Across 6A–6E warm runs, seconds 26–31 contained 8 of 10 complete seconds with ≥50 ms frames. In the profiled runs, six of seven such frames in this window had ≥1,000 mip ops. Check whether preparation delays queue submission before changing synchronization.
- [x] **Check pipeline wait recurrence in 6C.** The 35.095 ms wait in 6B at second 26 did not recur. Longest measured 6C wait was 3.082 ms at second 50. Track separately from the mip bursts in seconds 26–29.
- [ ] **Investigate streaming bursts.** In 6A, three of four warm frames ≥50 ms had 1,618–2,386 mip ops. Separate texture acquisition and list opening from resolution and command recording. Check small sends separately for ride 3 second 48. Preserve mip ordering, all detail levels and visual quality.

## Pass #5B — 2026-12-15

- [x] **Validate Route 1 after restoring above-normal priority.** Warm 35.505 FPS, 21.47 FPS 1% low, 42.5365 ms P99. Better lows than Pass #5, still behind 4A. See [benchmark history](benchmark%20history.md).
- [x] **Verify SAM/ReBAR.** Windows allocated a 16 GiB large BAR for the RX 6750 XT. D3D12 reports GPU upload support and the GPU upload mapping test passed. Leave BIOS settings alone.
- [x] **Audit direct writes before enabling them.** Pass #6 connects the previously unused mapping behind explicit opt-in and conservative ordering checks. Live coverage remains open.
- [x] **Prepare separate scatter measurements.** Counters and mixed-queue validation landed in Pass #6. See the open 6A/6B tests above.

## Pass #4 — 2026-12-15

- [x] **4A, command recording and streaming** — Inline up to three title root constants, use stack storage for up to three barrier groups on record and replay, create back lists outside the recording lock, skip unused prefix read indices, yield during descriptor contention and retry immediately after wake, batch RT slot publication, and decommit cold whole blocks outside the pager locks. Keep the existing retention cap, in-flight read protection and synchronous allocation rollback.
- [x] **4B, opt-in only** — `LARP_SCOPED_BARRIERS=1` scopes promoted constant copies. Aliased or unclassified sources retain the global UAV barrier. General title barriers, RT ray lengths, shader translations and quality settings stay unchanged.
- [x] **Measure 4A against Pass #3 Run 5A** — 36.41 vs 36.855 FPS warm (−1.2%). See [benchmark history](benchmark%20history.md). Ride 3 reached a 21.91 FPS 0.1% low, while ride 2 had a 61.26 ms hitch in measured second 33.
- [x] **4A.1 profiling build** deployed with verified 4A backup. The [ride profiler](crates/larp-gpu/src/ride.rs) captures upload stages, submission stalls, title barriers, sync waits, hair dispatches and promoted copy coverage. See [benchmark history](benchmark%20history.md) for the offline tests and counter definitions.
- [x] **Measure seconds 31–37** on 4A.1. Six of nine ≥50 ms warm frames occurred earlier, in seconds 24–30. Inspect mip bursts and small-buffer sends. Retain matched RAM and VRAM conditions for repeat comparisons.
- [x] **Verify 4B coverage** — zero promoted copies across 6,321 measured frames. Reserve the toggle for a scene with confirmed coverage.
- [ ] **Trace hair IB consumers** after the UAV store in `48426bae580a080c`. Correlate direct and indirect dispatch counts with `FullGlobals`, `SyncWaits` and queue gaps. Establish resource identity and ordering before changing any barrier.
- [x] **Offline screening of #2511 and #2512** on 20 shaders. Nineteen conservative guard removals across four programs, including one reflection shader. Zero discard or output-arm removals. Keep both candidates outside the player while the live performance and image tests below remain open.
- [ ] **Check visual parity separately** using matched full-resolution frames and motion sequences. Inspect car paint and glass, wet roads, rain streaks, shadows and bright edges. The saved 5B settings report `reflection_quality = title (low)` and 1920×1080 output. Verify internal render size separately. Keep an existing reflection issue distinct from a change introduced in 4A or 4B.

## Active Pass #3 Targets (Multi-ms GPU Bottlenecks)
These directly pair our `Route 1` `LARP_GPU_TIMING=1` hotspots with verified upstream fixes from `larpcity/larp` (`v1.4-rc.1` / `main` / `#6874`), `vodka-rdna` (`v1.4.1-pre.2`), and `CNF-KittyGasm`:

### Track 1 — `0%` Shader-Cache-Churn Bandwidth, Sync & VRAM (`larp-gpu`)
- [ ] **Upload arena recycling (#6796).** Pager retention already exists (`LARP_ARENA_KEEP`, default 256 MiB). Audit off-lock decommit separately. Shadow and fed-heap staging already recycle 16 MiB arenas. Measure the remaining texture upload allocation and retirement cost first. Defer Kelvaroq's tiny readback ring pending size and allocation-stall counts. If material, test bounded reuse only after the last consuming queue fence, including texture event holds.
- [ ] **P1 · Title Barriers & Hair IB Sync Audit (`barriers.rs`, `list.rs`, `48426bae580a080c`):**
  - Audit `4.12–5.65 ms/frame` (`611–725 cmds/f`) `title barriers` and `48426bae580a080c` (`CSGenerateHairIB`, `0.39–7.62 ms/f`, max `22.18 ms`) queue/barrier stalls.
- [x] **P1 · Native `1080p` Line Scaling (`larpcity #6803`):** Implemented exact native render sizing (`scale >= 1.0`) in `dlss.rs` & `settings/look.rs` instead of 16-pixel rounding to `1072`/`1088`.

### Track 2 — Root SRVs & Hot Shader Descriptors (`larp-shader` / `larp-gpu`)
- [x] **P0 · Constant Views & List Words as Root SRVs (`larpcity #6874`, `iurysf:constant-root-srv` / `root-srv-2-list-words`):**
  - Promoted constant view-heap descriptors to root SRVs (`LARP_CONSTANT_ROOT_SRV=1` default ON) and fixed list words to root constants (`LARP_ROOT_SRV=2` opt-in).
- [ ] **P0 · Guarded `NonUniform` Waterfalls (`3cf39f4495b908d0`, `e06a21f3cea46973` — Worklist #2):**
  - Audited remaining `nonUniformIndex = true` `createHandleFromHeap` calls (`%273` / `%275`): all sit behind sentinel-index guard branches (`icmp ne 0 / 0x3fffffff`) where `hoist_heap_handles()` intentionally preserves `nonUniform=true` safety. Keep untouched unless replaced cleanly or proved safe across inactive sentinel lanes.
- [ ] **P1 · Shadow Shader `191ecaed66eea3b1` (`CS_ShadowRenderTiledCascades`, `1.29–2.55 ms/f`):**
  - Audit replacement HLSL (`shaders/replace/191ecaed66eea3b1.compute.hlsl`) for RDNA 2 Wave64 register pressure & view lookups.
- [ ] **P2 · Safe AMD `FAST_FP` (`0x19`, no `nnan`/`ninf`) (`vodka-rdna v1.4.0`):**
  - Keep strict default off for 1:1 parity, optionally harden `0x1f -> 0x19` for opt-in `FAST_FP` testing.

### Done in Pass #3 (`2026-12-15`, `4A906261...` — Route 1 runs 5A and 5B complete)
- [x] **Ported `larpcity/larp #6874` (`root-srv-1-constant-views` + `root-srv-2-list-words`):** Implemented `DirectConstant` (`t128..`, `LARP_CONSTANT_ROOT_SRV=1` default ON) + `USER_LIST_WORD` root constants (`LARP_ROOT_SRV=2` opt-in), `HostPipeline::build` over-64-dword budget fallback, `shader_cache` `Version=3`, `note_card_write` / `card_constants_padded`, and `opt.rs` restored missing `pr3145_tests`.
- [x] **Ported `larpcity/larp #6803` (`1080p` exact native render sizing):** `dlss.rs` & `settings/look.rs` return exact `(width, height)` when `scale >= 1.0`.
- [x] **Verified offline:** `larp-shader` `213/213`, `larp-gpu` `506/506`, `larp-hle` `272/272` (`0` failed); `17/17` shaders + D3D12 PSOs validated with `bin\shader-replace` (`0` replacements refused under default `LARP_CONSTANT_ROOT_SRV=1`; note `b58eb3ca6ee46427` prebuilt HLSL replacement refuses & falls back to translated shader under `LARP_ROOT_SRV=2` because `t252` is removed); Top-8 DXIL sizes trimmed further (`39f0e9aeb156a61c` `heap 66->35`, `19acd330dacc8f32` `heap 180->155`, `d4f7cbbbf181e452` `heap 253->152`).

### Done in Pass #2 (`2026-12-15`, `7EDD057F...` — `38.3` avg, Run 4B `LARP_KEEP_SRV_LAYOUT=1` `24.67 / 21.56` warm lows)
- [x] **DCC/HTILE SRV Layout Preservation (`LARP_KEEP_SRV_LAYOUT=1`, `vodka-rdna #78`) & Off-Lock `ownedslab` Heap Drops (`#6276`):** Added `bracket_in_list` / `HostList::layouts_for_read_copy` / off-lock `SLABS` & `SHARED` drops (`506/506` `larp-gpu` tests). Benchmarked A/B: avg FPS flat (`38.3`), warm lows slightly smoother (`24.67/21.56`). *(Kept on for now — remove `LARP_KEEP_SRV_LAYOUT=1` if any artifact appears.)*
- [x] **12 GB OS-Budget VRAM Protection (`cardmem.rs`):** Added `card_past_budget` (`used > budget` -> level `3`) while keeping `CARD_OVER_MOST = 2` under target.
- [x] **Same-Predicate Diamond Fusion (`thread_same_pred_joins`) & Exact `v_mul_legacy_f32` / `FAbs` Cleanup (`opt.rs`):** Validated across `207/207` `larp-shader` tests & `26,084` GTA VI shaders (`-12.2 KB` `a53a7977fe762268`, `-10.3 KB` `19acd330dacc8f32`, `-9.4 KB` `d4f7cbbbf181e452`).

### Done in Pass #1 (`9f8d119` — `2026-12-15`)
- [x] **Constant `waveReadLaneFirst(Const)` folding** in pixel shaders (`19acd330dacc8f32` `heap 180->160`, `d4f7cbbbf181e452` `heap 253->196`) while keeping dynamic `keep_first_lane` per-block (`59b1ba494f18c894` RX 6000 fix).
- [x] **Post-descriptor trivial `Op::Phi` collapse + `get_dimensions_handles()`-scoped `nonUniformIndex` cleanup** (`39f0e9aeb156a61c`: `heap 66->39 (-41%)`, `phi 517->475`, trivial `22->0`).
- [x] **GPU-work-midpoint FG pacing (`LARP_FG_PACE_MADE`) & 12 GB texture heap slab right-sizing (`3c7f388`, `003f7f1`)**; benchmarked Wave64 vs Wave32 (`37.03` rejected) and verified Pass #1 stability (`39.12 / 37.77 / 37.65 fps`, `0` crashes).

### Track 3 — VODKA `v0.7.3` / `v0.7.4`, Open PRs & Upstream Backlog (`0%` Cache-Churn / Parity / Shader)
Reviewed `skuza-oss/vodka` (`v0.7.2`–`v0.7.5` + open PRs/issues), `VGLALALA/vodka-rdna` (`v1.4.1-pre.2` + open issues/PRs), and `larpcity/larp` (`v1.4-rc.1` + open PRs). `LARP_HEAP_DIRECT` was already present. The grouped items below remain open where only part of the work landed in 4A or 4B.

#### Shader Compiler (`larp-shader` — offline RGA / DXIL / PSO verified first)
- [ ] **P0 · Unwrap Safe `v_mul_legacy_f32` Zero Guards (`vodka PR #2511`, `simplify_legacy_muls`):** Unwrap `select(eq0, 0.0, a * b)` guards whenever every consumer maps `NaN -> 0.0` bit-exactly (`Saturate`, `FMax(0.0, x)`, etc.). Directly targets **`a53a7977fe762268`** (`2,348` `v_mul_legacy_f32` guards, `0.46–1.64 ms/f` / `285 KB` DXIL).
- [ ] **P1 · Deduplicate `dx.op.discard` & Dead `storeOutput` Arms (`vodka PR #2512`, `dedup_discards`):** Deduplicate identical `dx.op.discard(82, cond)` calls per block & drop `false` discriminators/dead `storeOutput` select arms in MRT alpha-tested G-buffer pixel shaders (`43fc2af1f70920f1`, etc.).
- [ ] **P2 · Heap Byte-Offset Views (`larpcity PR #6846` / `#6847`):** Read heap word bytes 4/8/12 bytes into a unit and name byte-offset buffer views off 16 in heap view.

#### CPU Prep, Scheduling & Barrier Stalls (`larp-gpu` / `larp-hle` — zero shader cache rebuild)
- [ ] **P0 · Scoped Barriers & Enhanced Buffer Barriers (`vodka v0.7.3/v0.7.4` `VODKA_SCOPED_BARRIERS=1` / `#2554`):**
  - Replace coarse `SYNC_ALL` waits/UAV barriers with scoped execution/buffer barriers (`#6757` BVH UAVs, `card_constants_padded` GPU-write visibility for rain particle counters). Targets **`4.12–5.65 ms/frame` `title barriers`**!
- [ ] **P0 · Submission Planner & Command List Prep (`vodka #2478`, `#2469`, `#2450`, `#2440`, `#2473`):**
  - Skip building prefix read index when submission tail has no later title writes (`#2478`); preserve promoted fills across non-overlapping barriers (`#2469`); skip double priority marks (`#2450`), short-batch sort-key allocs (`#2440`), and small root-constant heap allocs (`#2473`). Targets `4.2–6.5 ms/f` CPU prep (`6,000–10,000` draws/f).
- [x] **P0 · Translator Priority, Copy-Queue & Bench Overhead Cleanup (`list/thin.rs`, `host.rs`, `ride.rs`):**
  - Implemented `PriorityMode::Demand` (`list/thin.rs`, opt-in via `LARP_THIN_PRIORITY=demand`; reverted default back to `Above` in Pass #5B per `VODKA PR #2352` after Pass #5 recorded worse lows on 6C/12T), per-submission `copy_send` `PendingCopy` coalescing (`host.rs`), `mips_send` `MIPS_SCRATCH` + push-time upload-buffer dedup (`host.rs`), and opt-in `LARP_BENCH_PROFILE=1` (`ride.rs`). (Already present: `LARP_HEAP_DIRECT` scaffolding with a mapping disconnected until Pass #6, `runtime.rs` EcoQoS disable, `sendprep #2478`, `Root::Short #2473`, `pager.rs` deferred cold `VirtualFree`, `rt.rs` `publish_builds`.)
- [ ] **P1 · Further Worker & Sync Tuning (`vodka v0.7.4`):**
  - Dynamic LPT render-phase splits (`track_cell` + 4-way Lighting/Phase 11), `safecopy::Step` release elision (`#1260`), `texture_drain` scratch/barrier tuning. See the independent scatter test above.

#### VRAM Leakage, Pool Fragmentation & Streaming (`larp-gpu` — zero shader cache rebuild)
- [ ] **P0 · Long-Session VRAM Creep & Sparse Geometry Heaps (`vodka #2358`, `#2375`, `#2457`, `#6865`, `#6852`):**
  - Isolate `4 MiB` sparse geometry chunks into dedicated `CardGeometry` heaps (`#2457`) instead of saturating shared `64/128 MiB` `Card` heaps; audit `no_pool` / pooled command-allocator retirement (`#2358`/`#2375`); add `fast-bcpack 0.2.0` (`#470`), off-thread `larp-heap-release` teardown (`256 MiB` cap), dynamic kept mip ceiling (`#6852`), and `PageBits` 64 KiB radix (`watch.rs`).

#### RDNA 2 Visual Parity & Stability Checks (Open Backlog)
- [ ] **P1 · Rain Streaks, Water/Puddles, Car Glass & Reflections Parity Audit:**
  - Verify falling rain streaks work under `#6874` (`vodka #2554` / `v0.7.4`).
  - Audit car reflections graininess at `1080p` native TAAU (no FG/upscale), wet sand/puddle black tiles (`vodka #2475` RDNA 2), water local-light dark strips (`vodka #2585` `6f225b641c5b0708`), bright interior reflections (`vodka #2582`), and car-window bands (`vodka #2573` / `vodka-rdna #141`).
  - Keep `LARP_KEEP_SRV_LAYOUT=1` OFF whenever testing FSR 2× FG (`vodka-rdna #128`), and evaluate `vodka #2539` (AMD replacement swapchain FG pacing) when testing FG later.

---

3. The consolidated RX 6750 XT optimisation worklist
This is the useful part. I've merged overlapping reports into distinct engineering tasks. The list is ordered by potential impact, not by how easy each task is.

Priority: P0 = investigate first · P1 = high-value optimisation · P2 = secondary · P3 = experimental
A. Shader compiler and GPU execution
P0 · Highest potential
1. Reduce VGPR pressure in translated compute shaders *(Pass #1: `-41%` heaps & `-42` phis on `39f0e9aeb156a61c`; continuing in Pass #2 on `3cf39f4495b908d0`/`e06a21f3cea46973`/`191ecaed66eea3b1`)*
- Target 39f0e9aeb156a61c first.
- Investigate the 256 VGPR allocation and 2,624-byte scratch spill.
- Examine SGPR pressure, wide control-flow merges and phi-node copies.
- Test alternate CFG lowering strategies.
- Measure VGPRs, SGPRs, scratch usage and ISA instruction count.
2. Optimise repeated descriptor heap lookups *(Pass #1: constant pixel samplers & `39f0e9aeb156a61c`; Pass #2: repeated `%cond`-guarded heaps in `3cf39f4495b908d0`/`e06a21f3cea46973` + `larpcity #6874` root SRVs)*
- Investigate the repeated createHandleFromHeap lookup.
- The issue reports the same table lookup repeated across 78 blocks.
- Explore safe reuse and hoisting of uniform heap handles.
- Preserve non-uniform descriptor indices where threads genuinely differ.
3. Optimise shader control-flow structure
- Investigate wide phi merges and unrolled grid/bitmask searches.
- Test CFG restructuring without breaking wave-uniform assumptions.
- Avoid blindly disabling LARP_LOOP_EXIT or LARP_JOIN_EDGES: the reported experiments made register pressure worse.
4. Improve scratch-memory spill reduction
- Identify shaders with excessive scratch operations.
- Reduce register pressure before attempting instruction-level micro-optimisations.
- Measure actual GPU execution cost, not just DXIL size.
5. RDNA 2 wave-width optimisation *(Tested `wave_lanes=32` in Baseline #2: regressed `-1.2 fps` + jagged blocks -> keeping Wave64 default)*
- Compare wave32 and wave64 translation.
- Measure VGPR/SGPR allocation and scratch usage.
- Test per-shader wave selection rather than assuming one width is always best.
The first four items are strongly motivated by LarpCity's RX 6750 XT shader investigation. Its measurements show that some seemingly obvious compiler switches do not improve the dominant shader. 
GitHub+1

B. Stability and device-removed crashes
P0 · Must investigate
6. Deferred command-list stability
- Reproduce the RX 6950 XT 0x887A0006 issue.
- Compare defer_lists = on against off.
- Run long sessions, not just short benchmark loops.
- Measure any performance cost of disabling deferred lists.
7. Descriptor heap correctness
- Verify descriptor heap indices are handled correctly on every shader stage.
- Keep pixel-shader and compute-shader handling distinct.
- Ensure GPU descriptor tables remain alive until command execution completes.
8. Non-uniform resource indexing
- Audit compute shaders that use per-thread resource indices.
- Verify NonUniformResourceIndex is preserved.
- Check first-cutscene, damage-effect and water-related shaders.
9. Ray-tracing resource lifetime and barriers
- Test TLAS/BLAS rebuilds and swaps.
- Verify descriptor and acceleration-structure lifetimes.
- Audit UAV barriers and resource transitions.
- Reproduce device removal in water, shadow and high-load scenes.
10. AMD driver timeout diagnosis
- Capture DRED breadcrumbs and GPU crash data.
- Identify the final shader/mesh/dispatch before a device-removed error.
- Separate driver compiler crashes from invalid resource access and GPU page faults.
The RDNA 2 crash reports and KittyGasm's ray-tracing fixes make these important stability targets. 
GitHub+3

C. VRAM and memory management
P0 · Very relevant to 12 GB
11. Dynamic streaming-budget control
- Track actual DXGI memory budget rather than relying only on physical VRAM capacity.
- Adjust streaming pressure when the GPU exceeds its available budget.
- Avoid texture/geometry eviction loops.
- Compare different streaming budgets at 1440p and 4K.
12. Memory slab allocation
- Investigate KittyGasm's 16 MiB slab slack and reduced slab growth.
- Measure fragmentation, allocation failures and memory overhead.
- Determine whether the strategy benefits 12 GB cards.
13. Low 4 GiB virtual-address-space protection
- Investigate low-address-space reservation and fragmentation.
- Test warm starts after repeated game launches.
- Check whether graphics heap allocation fails under heavy driver/cache mappings.
14. Long-session VRAM leak detection
- Track VRAM from launch through 60–90 minutes of play.
- Record dedicated and shared GPU memory.
- Identify whether the FPS drop comes from memory pressure, paging or an actual leak.
The RX 6600 XT report specifically describes FPS collapsing once VRAM is exhausted. KittyGasm's 12.5 GiB threshold is particularly interesting for your 12 GB card. 
GitHub+1

D. Frame generation and frame pacing
P1 · High practical value
15. Improve FSR 3.1 frame-generation pacing *(GPU-work-midpoint `LARP_FG_PACE_MADE` landed in `3c7f388`)*
- Investigate sawtooth frame times.
- Compare LARP's pacing against AMD's FidelityFX swapchain.
- Test the new GPU-work-midpoint pacing in KittyGasm.
- Measure generated-frame consistency and input latency.
16. Frame-generation visual correctness
- Investigate ghosting around cars, shadows and moving objects.
- Test HUD-less generation.
- Check edge smearing during camera rotation.
- Investigate tree/building flicker when FG is enabled.
17. FSR 4.1 on RX 6000
- Compare FSR 3.1.6 against FSR 4.1.
- Test Native, Quality, Balanced and Performance.
- Measure image quality and GPU cost independently.
- Investigate the reported FSR quality regression between KittyGasm versions.
18. FSR frame-generation compatibility
- Test 2× generation with FSR 3.1.
- Compare against the newer optional generation paths.
- Check for black screens, flickering, stutters and driver resets.
Sources: 
GitHub+4

E. Pipeline compilation and CPU/GPU scheduling
P1 · High practical value
19. Background graphics-pipeline compilation
- Investigate first-draw compilation on the game thread.
- Precompile frequently used pipelines in the background.
- Avoid stalling the game when entering new locations.
- Ensure background compilation does not starve actual game rendering.
20. Pipeline cache efficiency
- Compare warm and cold pipeline caches.
- Investigate cache invalidation after shader translator changes.
- Check AMD driver cache behaviour separately from LARP's own cache.
21. Shader compilation thread scheduling
- Test different compile-thread counts.
- Measure CPU utilisation, shader build time and game responsiveness.
- Investigate whether maximum compile concurrency causes driver instability.
22. CPU-core placement
- Compare fast-core scheduling against Windows-managed scheduling.
- Measure CPU-bound frame times and shader compilation throughput.
- Check whether the 9600X benefits from different worker placement.
LarpCity's pipeline investigation describes a particularly useful benchmark methodology: warm and cold driver caches, first-draw wait count, total blocked milliseconds, p95/p99 frame times and CPU/GPU contention. 
GitHub

F. Rendering correctness and visual quality
P1–P2
23. Tree, building and streetlight flicker
- Audit copy-queue synchronisation.
- Investigate inline-copy and ReBAR interactions.
- Compare FG enabled versus disabled.
24. Shadow and ray-traced shadow correctness
- Check missing shadows, flickering and black objects.
- Validate RT resource transitions and acceleration-structure lifetimes.
25. Breakable-glass prepass
- Verify the RDNA 2-specific startup-stall workaround.
- Check car-window rendering after skipping the prepass.
- Ensure the fix does not remove unrelated visual effects.
26. Water and lighting correctness
- Check green water, green lights and missing effects.
- Verify compute shaders use correct resource indices.
- Check whether descriptor heap optimisations alter visual output.
Sources: 
GitHub+2

G. Benchmarking and diagnostic infrastructure
P2 · Enables everything else
27. Per-shader GPU timing
- Record the most expensive shader hashes.
- Track per-shader execution time.
- Compare compiler variants without relying solely on overall FPS.
28. Automatic regression detection
- Compare average FPS, 1% lows, 0.1% lows and frame-time percentiles.
- Detect visual regressions alongside performance changes.
- Keep the same route and game settings for each build.
29. Long-duration stability testing
- Test 15, 30, 60 and 90-minute sessions.
- Track GPU memory, driver resets, crashes and frame-time degradation.
- Include driving, water, combat, cutscenes and crowded scenes.
30. Automated shader compiler analysis
- Extract translated DXIL.
- Compile with AMD Radeon GPU Analyzer for gfx1031.
- Record VGPR, SGPR, scratch-memory and ISA statistics.
- Use offline compiler analysis to reject bad shader changes before running the game.
The LarpCity #6046 investigation already demonstrates that this offline RGA approach can make shader experiments much faster. 
