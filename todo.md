# RX 6750 XT Optimisation Worklist & Pass #4

## Upstream Tracking Registry (Checked 19 December 2026)

| Project | Repo / Mirror | Latest Checked Pin | Focus / Relevance |
|---|---|---|---|
| **VODKA** | `skuza-oss/vodka` (`git.gtahub.st/skuza/vodka`) | `v0.8.1` + `#4360`, `#4381` (2026-12-19) | `v0.8.0`/`v0.8.1` runtime & RDNA fixes landed (`#4270` `Scratch`, `#4232` shared 4 KiB pager guard, `218c354300` `LARP_FRAME_CATCH_UP`, `#4360` `LARP_WINDOW_FENCE`, `#4381` same-frame sample refresh, `65,535` direct dispatch clamp, FSR gap reset, XMA quant-step fix) |
| **VODKA-RDNA** | `VGLALALA/vodka-rdna` | `v1.4.2` / `18569b68ae` (`#364`, 2026-12-19) | Oversized indirect dispatch splits (`#4224`/`#349`), `record_room` 40k draw-record pool guard (`#3802`), ordinary-filter mip bias fix (`#4160`), `LARP_LOOP_FOLD` (`#336`), `LARP_LOOP_TAILS` (`#196`), `LARP_CSE_LOCAL=bools` (`#4113`), `LARP_HAIR_TILE_SHADOWS` (`cb8e29b5b8`), small `v0.8.x` ports (`1b3313260f`) |
| **larp-more-better** | `larp-more-better/larp-more-better` (`git.gtahub.st/larp-more-better/larp-more-better`) | `v0.7.0-hotfix2` (2026-12-18) | CPU mip0 single-detile & direct mip file reads (`#219`), comparison sampler `0x80` fix, water/fog race & bounds rules, `hair.rs` sun tile shadows |
| **larp-frontier** | `git.gtahub.st/cuddlyblanket/larp-frontier` | `larp-more-better` upstream base | Upstream compiler/engine changes feeding LMB |
| **Victory Bogdy** | `git.victorybogdy.com/victory-bogdy/victory-bogdy` (`git.gtahub.st` frozen at `V2.5.0`) | `v2.7.0` (`171c919d`, 2026-12-18) | Full `NOTICE.md` & `build-info.json` audited (still `VODKA v0.7.3` base; all applicable AMD/RDNA 2 items already in this repo; RX 9000 `fg_proxy` excluded on RDNA 2) |
| **Kelvaroq** | `bardaexe/Kelvaroq` (`git.gtahub.st/recklessfish/kelvaroq`) | `test.46` (`211e332`) | Reload-aware idle memory trim & readback ring |
| **CNF-KittyGasm** | `git.gtahub.st/ajcorrea/CNF-larp` | Source mirror | Slab slack, ray-tracing barriers/lifetimes, C++17 DXC toolchain |
| **larp-amd / LarpCity** | `iceboerg00/larp-amd` (`amd-4.7.3`–`4.7.4`), `larpcity/larp`, `jaxe`, `wizard369op/wizardslop`, `VIrage-bench/VIrage` | `amd-4.7.4` / `v1.4-rc.1` / `VIrage v0.7.0` | RDNA 2 heap/quad workarounds, root SRVs (`#6874`), native `1080p` lines (`#6803`), memory patches, benchmark tracks |

## Pass 18 · Post-`2h 21m` Soak Bottleneck Closure (`blocked_ceiling` 2s Freezes, `HEAP_DIRECT_FAST`, `LARP_FRAME_CATCH_UP` & Upstream `v0.8.1`/`#4360`/`#4381` Fixes · 19 December 2026, `0%` shader rebuild)

- [x] **2h 21m 32s (`354,919` frames) `[MEASURED]` SoakVerified (`0` crashes, 50-min crash eliminated):**
  - `d869f10` ran continuously from `08:22:06Z` to `10:43:38Z` (`354,919` frames, `0` `0x887A0006` hangs, `0` dropped draws, `7.5 s` warm PSO startup hold; steady 40-min city window `09:10–09:49` averaged `43.4–44.7 FPS` / `22.5–23.3 ms`, `27.5–29.3 ms` P99, `2.79–2.93 ms` CPU prep, `99.6%` GPU busy).
- [x] **Pass 18A — Closed 2-Second World Freezes & 12 GB `blocked_ceiling` Thrashing (`crates/larp-gpu/src/pager.rs` + `manifest.rs`, `[MEASURED]` + `[ARCH]`, `0%` shader rebuild):**
  - `[MEASURED]` root cause in `plasy.txt`: running on Series S (`own_mb = 3,977 MB`) — and `auto_ceiling` capping `<14 GiB` cards to `physical / 3 = 4,080 MB` even on Series X — triggered `440,192` refused streaming maps per 5 s (`reason = "blocked_ceiling"`, `21,526` mip completions up to `269 ms`, `sending textures = 26–56 ms/frame`, `draws/frame` collapsing `9,019 -> 424` for ~2 s at `10:37:31–10:37:33` with GPU sitting 62% idle) while **`952 MB` of VRAM sat unused** (`card_mb = 9,074 MB` vs `target_mb = 10,027 MB`).
  - Raised `auto_ceiling` on `11..14 GiB` GPUs (`12 GB` RX 6750 XT) from `physical / 3` (`4,080 MB`) to `7/16` of physical VRAM (`5,355 MB` on `12,242 MB` / `5,376 MB` on `12 GiB`) and added runtime-only `LARP_STREAM_CEILING_MB` override (`[floor, own]`), while keeping `auto::managed`'s conservative `3,600 MB` floor and live per-frame `card + 128 MiB <= target` safety clamp intact.
- [x] **Pass 18B — Frame Catch-Up (`LARP_FRAME_CATCH_UP=1`) & Play Preset Safe-Write Hardening (`presets/launcher2.ps1`, `presets/launcher.ini`, `crates/larp-gpu/src/frame.rs`):**
  - `[MEASURED]` in `plasy.txt`: `LARP_HEAP_DIRECT=1` without `HEAP_DIRECT_FAST=1` wrote only `0.08%` in place across `6,666` gameplay seconds while serializing `7,305–22,078` writes/frame onto a single global mutex and disabling the 8 parallel shards.
  - Ported `skuza-oss/vodka` `218c354300` (`LARP_FRAME_CATCH_UP=1` in `frame.rs` + `manifest::RUNTIME_ONLY`) so short-timeout event polls take the latest passed tick once instead of compounding missed-tick jitter.
  - First enabled `HEAP_DIRECT_FAST=1; FRAME_CATCH_UP=1` (`d114e75`), then in `b8286b3` hardened `heapfeed/direct.rs` with explicit `!idle(...)` submission checks (`try_begin_fast`/`try_begin_slow`) and disabled `HEAP_DIRECT` / `HEAP_DIRECT_FAST` across all Play presets (`37/37` preset states passing `tools/test_launcher_presets.ps1`) so the 8-shard `written_sharded` path stays active safely while `Benchmark` / `Reference` presets remain untouched; pre-configured `launcher.ini` + `settings.series-x.1440p-fg-play.ini` to **`Series X · 1440p Balanced + 2x FG`** (`vram_saver = on`).
- [x] **Pass 18C — Upstream `v0.8.x` / `#4381` / `#4360` Runtime Stability & Pacing Fixes (`0%` shader rebuild):**
  - `cardmem.rs` + `mips.rs` (`skuza-oss/vodka#4381`): Tracked shared DXGI sample generation (`SAMPLE`, `sample_id`, `sampled_figures`) and keyed `mips::Store::looked` by `(frame, sample)` so mid-frame (>50 ms) DXGI budget refreshes immediately update kept-mip limits.
  - `barriers.rs` + `draw.rs` + `manifest.rs` (`skuza-oss/vodka#4360` + `v0.8.x`): Added `clamp_direct_dispatch` (`<= 65,535` groups/dim) and `Wait::WindowMask` (`LARP_WINDOW_FENCE`, default on, runtime-only) before `PS_DistantWindowEmissivesDeferred` (`a09dcf112c9345a7`) indirect draws.
  - `fsr.rs` + `xma.rs` (`v0.8.x` / `1b3313260f`): Added `Runtime::gap` history reset after skipped/failed FSR upscaler dispatches and fixed 5-bit `quant_step` extension boundary handling in `xma.rs`.

## Pass 20 · Dec 20 Upstream Port (`6a711dc1`, `bc305154`, `08c8d048`, Selective `3a3b2f31` GPU Passes & VB V3.0.0 Audit · 20 December 2026, 1-time shader rebuild)

- [x] **Deployed binary (`target\release\larp.exe` -> `E:\Archives\larp-amd-4.7.3 - Amit\bin\larp.exe`):** `SHA-256: 1576CDFB82BF0E88A8CCCFF321DFC3D03DD5F67463776FD73B38067F72A6AD52` (previous Pass 19 `62C0D07A` preserved at `bin\larp.pre-pass20-62C0D07A.exe.bak`).
- [x] **Phase A (`0%` shader rebuild items):**
  - **Falling rain enhanced buffer barriers (`barriers.rs`, `host.rs`, `vodka-rdna 6a711dc1`):** Replaced legacy UAV barriers in `HostList::card_constants_padded` non-scoped path with `barriers::card_copy_before` / `card_copy_after` enhanced buffer barriers so compute writes to weather particle GPU counters are visible to copies (preserving `zeros` padding).
  - **Opt-in `LARP_RAIN_FIX` (`apps/larp/src/rain.rs`, `weather.rs`, `run.rs`, `settings.rs`, `manifest.rs`):** Added free-roam rain fix for build `1.0.2.1` (default off, live F10 override `rain_fix`, runtime-only in warm manifest).
  - **Sharpening scratch trim (`sharpen.rs`, `host.rs`, `vodka-rdna bc305154`):** Added `trim_disabled()` / `take_disabled_copy` to free the idle NIS scratch texture on present once sharpening is turned off (existing FSR built-in RCAS default untouched; full `Mode::Rcas`/`Mode::Cas` + FSR-NIS redirect left separate because local `sharpen.rs` was NIS-on-DLSS only).
  - **Victory Bogdy `V3.0.0` batched fence-release audit (`host.rs::bury`, `manifest.rs`):** Audited `RETIRED` (keeps `rt::Remake` completion callbacks 100% synchronous) vs `RETIRED_RELEASE` (release-only COM uploads/shadows); bounded `RETIRED_RELEASE` drops to `LARP_RETIRE_RELEASE_BATCH` (default `4096`, `0` = unlimited) per `bury()` call.
  - **`skuza-oss/vodka d3491718` (`#2997`) warm startup pipeline workers audit (`pipeline/make.rs`):** Confirmed local AMD build already caps default workers at `8` (`larp #208` `amdxc64` crash protection); `d3491718` intentionally skips scaling when a vendor cap applies, so `workers.min(8)` is preserved intact.
- [x] **Phase B (1-time shader cache rebuild — all `DirectConstant` root SRV & RDNA 2 fixes intact):**
  - **`vodka-rdna 08c8d048` visual fixes (`opt.rs`, `by_hash.rs`, `cube_arrays.rs`, `rounded_point_samples.rs`, `lower.rs`, `lib.rs`):** Late `branch_on_plain_conditions()` after `narrow_raw_loads()` with 64-step xor cycle guard (`#3969` RDNA black terrain), `LARP_SUN_TILE_PACK` (`2f03a2df10503cef`), `LARP_CUBE_ARRAYS` (6 point/capsule far-streetlamp shaders), and `LARP_ROUNDED_POINT_SAMPLES` (`52a86f2c41d1882b` sun shadow pyramid). Local `shaders/replace/02737aba304c298a.compute.hlsl` already carries `CommittedStatus`/`FrontFace` guards.
  - **Selective `vodka-rdna 3a3b2f31` (`#410`) / `VODKA 0.8.1` GPU shader passes (`opt/guarded.rs`, `opt.rs`, `bitcode.rs`, `shader.rs`, `lower.rs`, `lib.rs`):**
    - `LARP_EARLY_DEPTH_RECOVER`: Hardware D3D12 `EarlyDepthStencil` recovery on eligible pixel shaders (`!quad_mask && !discard && !uav_writes && !rovs && !depth/stencil/coverage exports`; unit-tested).
    - `LARP_LIGHTING_GATES`, `LARP_WAVE_FAST_SKIP`, `LARP_LOOP_LIGHTING_GATES`, `LARP_PIXEL_WAVE_SKIP` (`opt/guarded.rs`): Skips unused private lighting/material cones behind `CondBr` / `dx.op.waveAnyTrue(113)` while preserving pixel helper lanes, derivatives, barriers, wave ops, and `waveReadLaneFirst` RDNA 2 guards (DXIL-validated).
    - `LARP_REMATERIALIZE`, `LARP_SCHED_LOADS`, `LARP_GFX_REG_OPT` (`opt.rs`): Cheap-integer lifetime splitting, load hoisting up to 12 ops past pure ALU/selects, and `lane_local_use`-guarded pixel `loadInput.*` sinking.
    - Verified `LARP_PINGPONG_EXCHANGE` is absent in this tree (already on the clean path).
    - **Kept intact & excluded to protect stability/ABI:** `DirectConstant` root SRV (`LARP_CONSTANT_ROOT_SRV=1`), `LARP_ROOT_SRV=2`, `LARP_LOOP_FOLD`, `LARP_LOOP_TAILS`, `LARP_CSE_LOCAL=bools`, `waveReadLaneFirst` non-pixel guard, `StaticSampler::from_words_for`, and strict FP (`FAST_FP` off). Deferred the remaining invasive `3a3b2f31` full `opt.rs`/`lower.rs` rewrite (`OptProfile`/`profiles.rs`, `sink_and_rematerialize`, `simplify_nextgen_idioms`, `fuse_cbuffer_rows`) until after Pass 20 on-hardware validation.
- [x] **Verification:** `cargo test --release --offline` across all 11 crates: **`1,469 passed; 0 failed; 59 ignored`** (`+24` new tests over Pass 19); `tools/test_launcher_presets.ps1`: **`37 preset states passed`**; `git diff --check` clean.
- [ ] **LLVM PGO Build Prerequisite (`tools/build-pgo.ps1`):** `llvm-profdata.exe` is not currently installed in the Rust sysroot (`1.98.1-x86_64-pc-windows-msvc`) or `PATH`. Run `rustup component add llvm-tools-preview`, build `-Mode instrument`, collect a real gameplay/Route 1 `.profraw` trace, merge into `target\pgo\larp.profdata`, then rebuild `-Mode optimize`.
- [ ] **On-Hardware Pass 20 Validation:** First launch after updating rebuilds the shader cache once (run Prepare Shaders or allow initial warm load). Confirm rain streaks, night/streetlamp lighting, sun shadows, zero GPU hangs, and compare warm Route 1 + gameplay FPS/pacing against Pass 19 (`62C0D07A`) / `Ref11_F66E`.

## Pass 19 · `v0.8.1` Placed-Texture Eviction, Alias Water Isolation, RT Visibility & Test/Sync Closure (`b8286b3` follow-up · 20 December 2026, `0%` shader rebuild)

- [x] **Placed Texture Unmap Eviction & Bounded TLS Cache (`resource.rs`, `resource/texture_at_cache.rs`, `pager.rs`, `descriptor/stage.rs`, `texevents.rs`, `cardmem.rs`):**
  - Ported `LARP_PLACED_UNMAP_EVICT` (default on) so pager unmaps (`free_map`) evict stale placed textures under `PLACED_TEXTURES` (`RwLock` + tombstones + `EVICTED_HELD` deferred reaper) and batch-invalidate staged views (`placed_textures_changed`), plus opt-in `LARP_TEXTURE_AT_CACHE=1` 16,384-entry weak TLS cache with handoff pinning (`pin` / `handed_off`) and `cardmem::summary` placed-texture census telemetry.
- [x] **Lazy Depth-Plane Twins & Target-Capable Invalidation Guard (`resource.rs`, `host.rs`):**
  - Added `LARP_LAZY_DEPTH_PLANES` (default on) using `OnceLock` on `Twin::plane` so depth-stencil textures only allocate their separate depth-plane twin at the first unordered access view (`plane_or_make`), and gated `HostTexture::drop` target-view invalidation on `is_target_capable(self.flags)`.
- [x] **Water `R11G11B10_FLOAT` Alias Isolation, Alias Copy Barriers & Swapchain Slot-Free Safety (`poolheap.rs`, `texture.rs`, `slotfree.rs`, `submitahead.rs`, `heapfeed/direct.rs`):**
  - Added `AliasPolicy` (`LARP_ALIAS_OWN` default `26` / `R11G11B10_FLOAT`, `LARP_ALIAS_WHOLE`, `LARP_ALIAS_SHARE_MIN`) with automatic headroom check + retry fallback in `lay_out`; bracketed `texture::alias` writes with explicit `WAR` + `RAW` `D3D12_TEXTURE_BARRIER`s (`alias_writes`) on both `Direct` and `Through` paths.
  - Updated `slotfree.rs` to wait `frames_for(swap_buffers())` frames (`max(3) + 1`), restrict stamping to `!busy || submitahead::on_worker()` (`may_stamp`), and drop early unstamped `LIMIT` eviction; tightened `heapfeed/direct.rs` (`!idle(...)`) and removed `HEAP_DIRECT` / `HEAP_DIRECT_FAST` from Play presets for 8-shard `written_sharded` safety.
- [x] **Ray-Tracing Cross-List Visibility (`#3295`), Slab Segregation & Scoped Barrier Opt-In (`rt.rs`, `manifest.rs`):**
  - Added `Recorded` / `Earlier` / `visible_version` tracking on top-level AS builds/copies so foreign unsubmitted lists bind the newest submitted version instead of unbuilt memory, added `LARP_RT_SLAB_MB` + `LARP_RT_COMPACT_SEGREGATE` (default on) to separate long-lived compacted BLAS slabs from transient builds, added NVIDIA/Wine `#6204` position-copy barrier, and gated `LARP_RT_SCOPED_BARRIERS=1` opt-in (`manifest::RUNTIME_ONLY`).
- [x] **Fixed Workspace Test Builds & Verified All Crates (`cargo test --release --offline`, `1,445 passed; 0 failed; 59 ignored`):**
  - Fixed `copy_stream::Upload` (`#[derive(Clone, Copy)]`), `list/thin.rs` `closed_list` (`fresh_state: false`), duplicate `#[cfg(test)] Module::reached` in `bitcode.rs`, `larp-deflate` `HELLO` stream vector (`lib.rs`), `pipeline/make.rs` `COMMIT_LOW` headroom assertions, and `watch::own_read_tests` `read_listed_now` end-address args; all 11 workspace crates + integration tests now compile and pass cleanly.

## Pending On-Hardware Validation (`Pass 18/19` · `0%` Shader Cache Rebuild Needed · 20 December 2026)

- [x] **Release binary build (`d869f10` + `d114e75`) & two crash-free soaks (`2h 21m` + `54m 09s`):** Completed (`123,843+` frames at `1440p Quality` on `d114e75`: `0` crashes, `0` 2-second freezes, `0` `>100 ms` post-load hitches, `2.20 ms` median CPU `prep_ms`, `99.7%` mean GPU busy, `5.4 s` warm PSO startup hold; RAM raised `4800 -> 5200 MT/s`).
- [ ] **Run Full Pass 19 Preset on Synced Package (`E:\Archives\larp-amd-4.7.3 - Amit`):** `larp.exe` (`62C0D07AD3A9ACC26327D2E10EA980CFD5285EA899926299A28C32C5D9617F6F`, previous `63A0D306` backed up at `bin\larp.pre-pass19-63A0D306.exe.bak`), `launcher2.ps1`, `launcher.ini`, and `presets\*.ini` synced & verified (`37/37` preset states passing); apply **`Series X - 1440p Balanced + 2x FG`** (`x_refined_1440_fsr_fg`) and verify stability, VRAM (`placed_textures` / `placed_evicted_held` growth elimination), water/reflections, and frame pacing alongside `5200 MT/s` DDR5.
- [ ] **3+ Warm Reference A/B Passes (`Reference · 1080p TAAU`, untouched baseline):** Capture `[MEASURED]` warm FPS, avg ms, `p99` (1% low) ms, `0.1%` low, `prep_ms`, VRAM headroom, and streaming refusal deltas against `Ref11_F66E` (`34.625 FPS`, `40.584 ms` P99).

## Pass 17 · Preset/INI/Launcher Bottleneck Removal, PS5 Pro Presets, UI Redesign & Hair Sun Shadows (`166cff7`–`d869f10`, 19 December 2026, `0%` extra shader rebuild)

- [x] **Removed Artificial `CARD_BUDGET_MB=9600` Bottleneck (`[ARCH]` 12 GB RX 6750 XT VRAM fix):**
  - `CARD_BUDGET_MB=9600` forced `cardmem::Figures::target() = 9,300 MiB` (`9600 - max(9600/32, 160)`), sitting *below* normal `9.4–9.6 GiB` Series X usage on the 12 GB RX 6750 XT (`~11.2 GiB` DXGI budget) and triggering continuous `LARP_STREAM_AUTO` cuts and texture compaction churn. Removed `CARD_BUDGET_MB=9600` across Play presets, `presets/launcher.ini`, and `presets/launcher.series-s-1440p.ini` so the engine uses real live DXGI budget (`~10.85 GiB` target), while keeping all `Reference` / `Benchmark` presets untouched for fair A/B testing.
- [x] **`launch2.ps1` Startup/Exit Bottleneck Fixes (`[ARCH]` PowerShell 5.1 latency elimination):**
  - Replaced line-by-line PS 5.1 `Get-Content | Add-Content` (`~7 MB` `play.log` file reopen per line on exit) with `<2 ms` `[IO.File]::CopyTo`, parallelized `Enter-VramSaver` graceful window close signals under one shared `2 s` timeout instead of serial `1.5 s × N` waits, and cached `system.log` WMI hardware queries for 24 hours.
- [x] **PS5 Pro Presets & Presets Tab UI Redesign (`presets/launcher2.ps1`, `presets/settings.ps5-pro.1440p-play.ini`, `tools/test_launcher_presets.ps1`):**
  - Added 4 **PS5 Pro** presets (`1440p Balanced`, `1440p Quality`, `1080p Quality`, and `1440p Balanced + 2x FG`) over 48 verified `larp-game/src/settings.rs` keys (`console` tier with `shadow_filtering=ultra`, `lens_distortion=off`, `chromatic_aberration=off`, `film_grain=off`, `motion_blur=off`, `depth_of_field=off`, `vignette=off`, `anisotropy=16`).
  - Redesigned `Show-Presets` in `launcher2.ps1` (pure ASCII `[char]0xB7` for PS 5.1 Windows-1252 safety) with an Active Setup + VRAM Saver hero card, instant category filter pills (`All`, `PS5 Pro`, `Refined FPS`, `Frame Gen`, `Pristine`, `Benchmark`, `Custom`), and a 2-column aligned card grid (`35/35` preset states passing `tools/test_launcher_presets.ps1`).
- [x] **Backlit Strand-Hair Sun Tile Shadows (`apps/larp/src/hair.rs`, `VGLALALA/vodka-rdna` `cb8e29b5b8`, `[ARCH]` visual parity fix, `0%` shader rebuild):**
  - Ported `LARP_HAIR_TILE_SHADOWS` (default on; `LARP_HAIR_TILE_SHADOWS=off` disables; registered in `manifest::RUNTIME_ONLY`), setting bit 28 of strand-hair draw flags after exact title-byte verification (`+0x3b10a5`) so sun-backlit hair receives tiled hair shadows even when `rt_local_shadows` stays at retail `Low`.

## Pass 16 · `sysOpt.md`-Verified RDNA 2 Shader Stability, Compute Scratch-Spill Elimination & Night-GI Pass (19 December 2026, 1-time shader cache rebuild)

- [x] **Pass 16A — `LARP_LOOP_FOLD` Before `s_barrier` (`VGLALALA/vodka-rdna#336`, `[ARCH]` RDNA 2 stability fix, `visual impact: none`):**
  - Added `Lower::fold_limits` (`lower.rs`, `LoopFold::Barriers` default in `emit/mod.rs`) so mesh and compute shaders containing `s_barrier` test jump-closed loop iteration limits at the loop's own dominating exit branch instead of branching stopped lanes early to `abort_block` (`Term::Ret`), eliminating RDNA 2 WGP `s_barrier` divergence deadlocks (`DXGI_ERROR_DEVICE_HUNG` `0x887A0006`). Loops already folded by `LARP_LOOP_EXIT` remain untouched.
- [x] **Pass 16B — `LARP_LOOP_TAILS` Loop Tail Duplication (`VGLALALA/vodka-rdna#196` + `skuza-oss/vodka#4113`, `[MEASURED]` RGA on RDNA 2 `32.0.21045.35002` + `[ARCH]` occupancy/spill boost, `visual impact: none`):**
  - Added `Module::duplicate_loop_tails` (`emit/bitcode/tails.rs` + `shader.rs` + 128-seed semantic equivalence & SSA/rollback tests in `opt.rs` & `tails.rs`), default-on for Windows AMD (`LARP_LOOP_TAILS=0` disables). Duplicates eligible side-entered join blocks inside natural loops (`+25%` growth cap with all-or-nothing rollback; excludes wave, quad, barrier, derivative, resource, `allocateRayQuery`, and non-joinable handle ops) before `single_latches()`, preventing `amdxc64.dll` `StructurizeCFG` path-ID state-machine VGPR explosion (RGA measured on RDNA 2 with `loop_exit` + `join_edges`: compute scratch-spilling programs `52 -> 8`, total scratch spill `87,712 B -> 1,392 B`, 256-VGPR programs `65 -> 1`).
- [x] **Pass 16C — `LARP_CSE_LOCAL=bools` on RDNA 2 (`skuza-oss/vodka#4113`, `[MEASURED]` RX 6800 / RX 6900 XT + `[ARCH]` `amdxc64.dll` miscompile workaround, `visual impact: none`):**
  - Kept pure `i1` (`and`/`or`/`xor`) CSE block-local (`read.get_or_insert` instead of cross-block `known` in `opt.rs`) by default on RDNA 2 (`host_is_amd() && host_is_rdna2()`; `LARP_CSE_LOCAL=0` disables, `bools@<hash>` scopes). Bit-equivalent SSA (`dxsim` 28/28 match) that avoids `amdxc64.dll` miscompiling cross-block `i1` masks across divergent loops in `5a51983c7d66607b` (`CS_IrradianceCache_ShadeVerify`) and `a53a7977fe762268` (`CS_IrradianceCache_Shade`, one of our top measured bottlenecks), cutting night GI on RX 6800 from `15.9 -> 0.29 ms/frame` (`p99 46 -> 34 ms` on 1-hour city night drive; `[HYPOTHESIS]` exact ms delta on RX 6750 XT pending 3-pass warm benchmark).
- [x] **Pass 16D — Comparison Sampler `0x80` Bitmask Fix & Water/Fog Data-Race/Bounds Fixes (`VGLALALA/vodka-rdna` `bee70e658d` + `215ce9c25c` / `LMB v0.6.3`, `[ARCH]` correctness/fidelity fixes):**
  - Added `StaticSampler::from_words_for` (`emit/sampler.rs`, `emit/mod.rs`, `shader_replace.rs`) so comparison instructions replace the 2-bit reduction field (`(filter & !0x180) | 0x80`) instead of OR-ing `0x80` onto min-samplers (`0x100 -> 0x180` max-sampler bug).
  - Added `CS_TemporalResolve2_Water` (`9a33a94e28209a2f`) full-res cross-tile store race fix and `CS_GenerateRayCoords` (`022eb4531da1421b`) screen-edge padding bounds check (`by_hash/code.rs`, `by_hash/fog_tile_bounds.rs`, `by_hash.rs`).
  - Bumped `key::EPOCH` `2 -> 3`, registered `loop_tails` and `cse_local_rdna2` in `key::REVISIONS`, added `LARP_LOOP_FOLD` / `LARP_LOOP_TAILS` / `LARP_CSE_LOCAL` to `SWITCHES` and `shader_cache::host_values`, and logged active settings at AMD device creation in `host.rs`.
- [x] **Still Explicitly Excluded (even with cache rebuild allowed — strict zero-visual-loss / zero-bug policy):**
  - Global `FAST_FP` (`LARP_AMD_FAST_FP` default-on: alters IEEE float precision, unverified in rain/weather/motion), `LARP_DEAD_OLD` (`dead_old.rs`: 3 of 4 shaders lack in-game shadow tests; v1 caused red tint), and RDNA 4 RX 9070 XT 12 replacement HLSL shaders (`#2060` translator hit-guard is already active in `rayquery.rs`). Note: `VODKA` latest release verified as **`v0.8.1`** (2026-12-19; 3 Tauri-launcher-only commits over `v0.8.0`, no `v0.8.8` exists).

## Pass 15 · `sysOpt.md`-Verified Upstream Merges (`vodka v0.8.0` + `vodka-rdna v1.4.2`, 19 December 2026, `0%` shader rebuild)

- [x] **Pass 15A — D3D12 Indirect Dispatch & Command-List Stability (`skuza-oss/vodka#4224` + `d96453a325` + `68bff35d45` + `03bb7da03c` + `28398694f6`, `[ARCH]` stability, `visual impact: none`, `0%` cache rebuild):**
  - Added `0f303afc7d91c03a` (`CS_TrailMapBlitBlurCombineFade_indirect`, requests `65,536` groups at *any* resolution over D3D12's `65,535` per-dimension limit), `1a90e86251be0059`, and `731a39171b568298` to `OVER` in `indirect.rs` (barriers in `barriers::title_groups` / `sync_wait` already record immediately onto `list.list7` in this tree).
  - Cleared `card_declared`, `card_closed`, and `card_fills` in `HostList::clear()` (`host.rs`) when their dirty bits are set so unsubmitted/released command lists never leak stale `Arc<Shadow>` ranges into recycled recordings, plus cleared diagnostics `texlevels::reset` in `HostList::drop`.
  - Added `DredGate` (`owner: AtomicU32`, `finished: AtomicBool`, `2500 ms` bounded wait, recursion-safe) around `fail` / `fail_runs` and a single `25 ms` hardware-DRED empty-output retry in `removal_data` so concurrent thread failures on `0x887A0006` cannot terminate the process mid-DRED-report.
- [x] **Pass 15B — Selective `#4270` Zero-Alloc Refresh Scratch & `FastSet` Copy-Back (`skuza-oss/vodka` `b86717595c`, `[ARCH]` CPU prep, `visual impact: none`, `0%` cache rebuild):**
  - Replaced `RefCell` `WATCH_SCRATCH` and per-refresh `Vec` allocations with re-entrant-safe, unwind-safe, `KEEP_BYTES`-bounded thread-local `Scratch` (`WATCH_SCRATCH` + `MARKS_SCRATCH` via `Cell::take`) in `shadow.rs`, wired `writes_marked_into` / `writes_guarded_marked_into` in `watch.rs`, and switched `Host::relay_card_back` / `Host::card_back` `seen` sets to SipHash-free `FastSet`. Scheduler default flips, ready-queue length, batch order, and `card_before` shortcuts from `#4270` remain intentionally excluded.
- [x] **Pass 15C — Shared 4 KiB Pager Slot Protection & Draw Record Pool Guard (`skuza-oss/vodka` `c21b51c3bb` / `#4232` + `VGLALALA/vodka-rdna` `64ecb2a40e` / `skuza-oss/vodka#3802`, `[ARCH]` stability, `visual impact: none`, `0%` cache rebuild):**
  - Tracked released/trimmed 4 KiB slots on shared 64 KiB small pages that still have active DirectStorage writes (`Small::resting`, `State::resting_small`, `settle_slots` paired with Pass 13's lock-free `InFlightDestinations`) in `pager.rs`, preventing premature reuse/corruption while neighbors keep the page alive.
  - Added `apps/larp/src/record_room.rs` (`LARP_RECORD_POOL`, registered in `manifest.rs` `RUNTIME_ONLY`) + `RecordRoom` hook entry in `larp-game/src/hooks.rs` to expand the title's 48-byte draw record pool from `20,000 -> 40,000` inside already-committed unused frame-heap space (`0` extra memory) and catch full-pool null dereferences (`+0x4f3fc13` access violation).
- [x] **Pass 15D — Sharded Texture Layout Cache, Single-Detile CPU Mip0, Direct Mip File Reads & Ordinary-Filter Mip Bias Fix (`skuza-oss/vodka` `a389ba2b79` + `3377e4e915` + `7971c019b5` + `VGLALALA/vodka-rdna` `9719ac4978`, `[ARCH]` streaming CPU, `visual impact: none` at `0.0` reference bias, `0%` cache rebuild):**
  - Added 1024-shard × 4-way bounded `LayoutShard` CPU cache (`shared_texture_layout`) for normalized `TextureDesc` layouts in `resource.rs` (built outside shard locks).
  - Detiled CPU-readable mip 0 once per slice (`cpu_mip0` in `mips.rs`) instead of twice, and read plain DirectStorage files directly into held private `Destination::Buffer` mip memory after early EOF/overflow validation (`check_file_range` in `dstorage.rs` + `FileId::size` in `dstorage/store.rs`), skipping staging `SCRATCH_A` copies.
  - Updated `mip_bias::apply` (`mip_bias.rs`) to detect comparison samplers via D3D12 `Filter` reduction bits (`reduction == 1`) rather than unused `ComparisonFunc != NEVER`, so ordinary filters carrying `ComparisonFunc = ALWAYS` (`CreateSamplerX`) consistently receive user-configured sharpness mip bias while `0.0` reference benchmark bias remains 100% unchanged.
- [x] **Explicitly Skipped / Deferred in Pass 15 (superseded for verified RDNA 2 shader items in Pass 16 above):**
  - Architecture-divergent or unvalidated patches kept out: `skuza-oss/vodka#4260` (`LARP_SUBBUF`, NVIDIA/Wine-only test, offset/zeroing risk), `VGLALALA/vodka-rdna#339` (`title_window` relies on `larp.wndproc` WindowProp explicitly absent in local `lifecycle.rs`), `skuza-oss/vodka#3543` (split-lighting mirror weights, local `subrender.rs` keeps lighting unsplit), `d3491718be` (`WorkerPlan` pool refactor absent locally), `8824de09fb` (`retry_archive` absent locally), RX 9000 swapchain FG proxy (`fg_proxy=on` flickers black on RX 6000), while `skuza-oss/vodka#3969` (`branch_on_plain_conditions`) and `skuza-oss/vodka#2060` (`COMMITTED_TRIANGLE_HIT`) were confirmed already active in local `opt.rs` and `rayquery.rs`.

## Pass 14 · `sysOpt.md`-Verified Zero-Regression GPU Scratch, 1440p VRAM Trim & ReBAR Copy-Queue Fast Paths (18 December 2026, `0%` shader rebuild)

- [x] **Pass 14A (completed, `skuza-oss/vodka#3680` + `#3688`, `visual impact: none`, `0%` cache rebuild):**
  - Switched GPU mip detile scratch reservation (`detile_gpu.rs` `output_buffer_in`) from first-fit to fullest-fitting active arena (`strong_count > 1`) before falling through to retired idle arenas, preserving large contiguous tails across the `8 MiB × 2` scratch pool and preventing mid-burst CPU detile fallbacks.
  - Added 16-frame `ReleaseWindow` (`>=128 MiB` physical chunk returns via `streamed::released_bytes`) in `mips::Store::trim` so area transitions near/above `Figures::target()` halve the automatic unused (`users == 0`) kept-mip ceiling for 30 frames while leaving explicit `LARP_KEPT_MIPS_MB`, active mips, and `7G` `MANAGED_RESERVE` untouched.
- [x] **Pass 14B (completed, `skuza-oss/vodka#4176` + `VGLALALA/vodka-rdna#298`, `visual impact: none`, `0%` cache rebuild):**
  - Extended `shadow::OwnedSend` with destination byte offset `at: u64` (`host.rs` `small_send` & `readback_up_send`) and upgraded `shadow/objdirect.rs` to 4 KiB `blake3` striped dirty-tracking (`LARP_OBJECT_STRIPED`, zero steady-state heap allocations via thread-local `SNAPSHOT` + `STRIPE_PLAN`, RAII `WriteEpoch` `SFENCE` drain) so unchanged 4 KiB pages skip both WC writes and `CopyBufferRegion` copies while busy dirty pages upload sub-ranges only.
  - Added opt-in `LARP_FIRST_SEND_RETRY=1` (default off, `shadow/first_retry.rs`) to yield the `buffers_mut()` write lock up to 2 times when `OWNED_SENDS` is contended during first uploads.
- [x] **Pass 14C (completed, `skuza-oss/vodka#4173` gated behind `LARP_HEAP_DIRECT_FAST=1`, `visual impact: none`, `0%` cache rebuild):**
  - Added opt-in 64-way lock-striped ReBAR WC fast path (`LARP_HEAP_DIRECT_FAST=1`, default off) in `heapfeed/direct.rs` + `heapfeed.rs` (`CARDS_OWN.read()` -> `CUT_GATE.read()` -> ascending `STRIPE_LOCKS` over 512 B marks), while keeping baseline `LARP_HEAP_DIRECT=1` (`LARP_HEAP_DIRECT_FAST` unset) 100% on Pass #6's `idle_for_write` path so verified `6E`/`Final84` behavior cannot regress.
- [x] **Pass 14D (completed, 1440p long-play `0x887A0006` / `0x67e8aa000` crash hardening, `visual impact: none`, `0%` cache rebuild):**
  - Deferred `rt::ended` shader-visible heap-slot cleanup behind `host::retire(EndStructureSlots)` and gated RT slot remakes under `made_locks` via `descriptor::remake_structure` (`descriptor.rs`, `descriptor/host.rs`, `rt.rs`) so an ended top-level structure never overwrites an in-flight RT slot or clobbers a slot already reused for a buffer/texture view during area unloads.
  - Guarded `mips::Store::find` on `s.hosted.ready()` (`mips.rs`) so un-drained `COPY_DEST` textures queued by `Store::enter` or compaction cannot be published early through a fresh mip handle before `Host::mips_send` runs.
  - Ordered `poolheap::send` tile mappings behind active `COMPUTE` flights (`host.tiles_send(true, ...)`, `poolheap.rs`) so `LARP_ASYNC_COMPUTE=1` flights finish using aliased 64 KiB physical tiles before `small_send` DMA-uploads into newly mapped tiled buffers.

## Pass 13 · Guaranteed Frametime/FPS & Lock-Free Contention Fast Paths (18 December 2026, `0%` shader rebuild)

- [x] **Step 1 (completed, `skuza-oss/vodka#4111`, regression guard over `#3348`):** Restored `LARP_DEFER_CLOSE` default-on (`true` unless `0`/`false`/`off`/`no`) in `host.rs` + docs while keeping zero-tradeoff `HostList::clean` and `State::reset_clean` fast paths (prevents the `+6.5%` city-route draw-bin regression measured when eager worker close defaulted on).
- [x] **Step 2 (completed, `skuza-oss/vodka#3431`, ~8% submit-thread layer CPU win):** Added 64 cache-line-isolated per-thread `OwnSlot` entries (`#[repr(align(128))]`) with Dekker `SeqCst` coordination against `CHANGES_LIVE` in `watch.rs` so `title_memory_reading` / `title_memory_reading_now` bypass the global `SPANS` mutex and shared `Vec` bounce when no mapping change is active.
- [x] **Step 3 (completed, `skuza-oss/vodka#3396`, `SmallSendUs` / `copy_spans` fast path):** Added overflow-safe `checked_add` and direct sorted disjoint-prefix emission in `host::copy_spans` before entering the `BinaryHeap` last-writer loop, preserving Pass 11 thread-local `COPY_SCRATCH` reuse.
- [x] **Step 4 (completed, `skuza-oss/vodka#4089`, `QueueIdleUs` & submit coalescing):** Added `Host::completed_fence` and coalesced adjacent ready `Held::Run` submissions in `queue::drain_held` across satisfied `Held::Wait` / `Held::Value` gates when cross-queue fence requirements are already met (stopping strictly at `Held::Signal` or unmet waits).
- [x] **Step 5 (completed, `skuza-oss/vodka#4088`, lock-free descriptor slot teardown):** Added 2048-bucket atomic `SHOWN_COUNTS` counting filter over the singleton `texevents::REGISTRY` (`by_handle` + `lingering`) so `texevents::not_shown` / `unshown` skip `REGISTRY` mutex acquisition on untracked handles.
- [x] **Step 6 (completed, `skuza-oss/vodka#2764`, 2–10x faster mip-piece tracking under `MIPS` lock):** Replaced `Change::done: BTreeSet<(u32, u32)>` with inline `PieceMasks` (`SmallVec<[u16; 4]>`, one 16-bit level mask per slice) in `mips.rs`.
- [x] **Step 7 (completed, `skuza-oss/vodka#3331`, lock-free DirectStorage pager probes):** Added 64 KiB page reference tracker (`InFlightDestinations` + RAII `InFlightGuard`) in `dstorage.rs` ahead of `destinations.meets(at, len)` so 64 KiB-aligned `pager` block reuse/take queries complete lock-free during streaming bursts.
- [x] **Step 8 (completed, `skuza-oss/vodka#2745` + `#4173` stripe refinement):** Skipped non-diagnostics `HostPipeline::state` string formatting/retention in `pipeline/host.rs` and shrank `LARP_HEAP_DIRECT` tracking `SPAN` from `64 KiB` to `512 B` in `heapfeed/direct.rs` (cutting adjacent-allocation `CopyPending` false sharing by 128x while keeping Pass #6 `idle_for_write` safety).
- [x] **Deferred pending upstream verification (intentionally skipped to protect build stability & shader cache):** `skuza-oss/vodka#4113` (`LARP_CSE_LOCAL` / RDNA 2 register-spill table: forces 100% shader cache rebuild and has an unresolved `5a51983c7d66607b` GI-verify correctness question flagged by its author).

## Pass 12 · RDNA 2 Crash Closure & Selected Upstream Carry-Overs (18 December 2026)

- [x] **Systematic RDNA 2 non-pixel `waveReadLaneFirst` guard (`2E898C11`) & Taskbar `Exit-VramSaver` fix:** Guarded provably wave-uniform divergent non-pixel heap handles (`lower.rs`, `shader.rs`, `key.rs` v2; `9,686` shaders including vertex `5d81780e36bf1a03`), added `0x3e7c51f5a390d0f0` to `RDNA2`, and verified **`16,022 / 16,022` D3D12 PSOs** (`0` failures / `0` `amdxc64` crashes), `219` `larp-shader` tests, `550` `larp-gpu` tests, and `25` preset checks. Left `!is_wu` unmarked because `NonUniformResourceIndex` on non-wave-uniform indices triggers `amdxc64.dll+0xd5ae70` (`0xc0000005`) on ~45 compute/vertex PSOs. Fixed `launch2.ps1` / `launcher.ini` (`vram_saver_explorer = off`) to prevent `0x05B4` taskbar hangs.
- [x] **P0 · Upstream CPU & GPU Submission Fast Paths (`skuza-oss/vodka v0.7.7`, `0%` shader rebuild):** Port `StagedMemo` + per-list `table_const_raw_srv` / `fed_table_srv_cache`, `FlatBundleCache` / `BundleRecordCache`, surgical static Root Signature 1.1 `Sent` invalidation, short-circuit empty thin command lists + lazy `spare_list` recycling, batched texture descriptor remakes (`remake_batch` skipping `Hold::Unchanged`), single-flush `CopyBatch`, lock-free `mips::sent`, and SplitMix64 texture-reader sharding (`ending3729` / `vodka-rdna #99`).
  - [x] **Step 1 (completed, 18 Dec 2026):** Added `descriptor::remake_batch` and switched drain/mip remake loops in `host.rs` to batched calls (preserves order, skips adjacent duplicate handles during one drain window).
  - [x] **Step 2 (completed, 18 Dec 2026):** Added per-list `fed_table_srv_cache` in `draw::State` (keyed by `(heap_key, record_words)`) and wired both table-walk paths to reuse cached `BYTES_IN_HEAP` words instead of repeating fed-heap lookup/hold work on repeated staged records.
  - [x] **Step 3 (completed, 18 Dec 2026):** Added per-list descriptor record decode cache in `draw::State` (`bundle_record_cache` keyed by `[u64;4]`) and switched hot table-walk decode paths to cached `record_from_words` reuse on the same host list.
  - [x] **Step 4 (completed, 18 Dec 2026):** Extended `bundle_record_cache` usage to the table const-check diagnostic walk path so repeated `snapshot.entries[...]` decodes also reuse the same per-list cached decode results.
  - [x] **Step 5 (completed, 18 Dec 2026):** Added a one-entry MRU fast path for per-list descriptor decode cache lookups (`bundle_record_mru`) to bypass hash lookups on immediately repeated descriptor words in hot table walks.
  - [x] **Step 6 (completed, 18 Dec 2026):** Switched diagnostics shard assignment to SplitMix64-mixed shard selection in `list::recording_shard()` to reduce deterministic shard collisions across concurrent recording threads.
- [x] **P0 · Upstream VRAM, Copy Slabs & 12 GB Headroom (`vodka v0.7.7` + `vodka-rdna v1.4.2 #233/#213/#260/#249`, `0%` shader rebuild):** Port `LARP_COPY_SLAB_REUSE` (`4 MiB` free-list copy slabs + GPU zero-on-reuse), `SetResidencyPriority` (`LARP_RESIDENCY_PRIORITY`: evict streamed textures/upload before render targets), `LARP_PACK_COPIES` (4 small copies/heap on `<17 GiB` AMD), earlier heap compaction (`192 MiB` slack) + `LARP_PAGING_SHED` (`50 ms` heartbeat), `LARP_TRIM_LIST_BUFFERS`, `LARP_GROW_COUNTS_COPIES`, strip-based BCPack decode, stale RT table retirement (`#2892`), and fast aligned geometry release (`#2844`).
  - [x] **Step 0 (audit, 18 Dec 2026):** Confirmed already-present/superseding implementations for this bucket: `LARP_COPY_SLAB_REUSE` with queued zero-on-reuse clears (`ownedslab.rs` + `Host::flush_slab_zeros`), `LARP_RESIDENCY_PRIORITY` (`residency.rs`/`poolheap.rs`), `LARP_PAGING_SHED` with `50 ms` paging heartbeat (`paging.rs`/`cardmem.rs`), `LARP_TRIM_LIST_BUFFERS` + `LARP_GROW_COUNTS_COPIES` (`perf_flags.rs`), and compaction slack policy in `texheap::compaction_wanted` (`COMPACT_SLACK_BLOCKS=3`, i.e. `192 MiB` at 64 MiB block size).
  - [x] **Step 1 (completed, 18 Dec 2026):** Added `LARP_PACK_COPIES` in `host::copy_send`: default-on for AMD adapters below `17 GiB` VRAM (overrideable by env), enabling direct in-order emission for batches with at least `4` small (`<=64 KiB`) heap copies targeting one destination heap, with fallback to span planning for all other cases.
  - [x] **Step 2 (completed, 18 Dec 2026):** Ported stale RT-table retirement (`#2892`) in `rt::ended`: heap-slot entries bound to a just-ended top-level address are cleared and remade immediately (to the empty top level), rather than waiting for a later title descriptor rewrite.
  - [x] **Step 3 (completed, 18 Dec 2026):** Ported fast aligned geometry-release lookup (`#2844`) in `pieces::released`: full `REACH` partitions now skip per-piece overlap checks while preserving exact release results (`meeting_released` + equivalence test coverage).
  - [x] **Step 4 (audit, 18 Dec 2026):** Confirmed strip-based BCPack decode is already present and active via `larp_formats::bcpack::decode` (`STRIP` chunked decode sink) and `dstorage::unpack` BCPack request flow; no additional port was needed.
- [x] **P0 · Worker Autosaves, Contention & Menu-Blotch Stability (`vodka-rdna v1.4.2-pre.3 #243/#271/#204/#256/#259` + `LMB v0.6.2`, `0%` shader rebuild):** Move autosave writes off the game thread (`#243`, removing `300–1400 ms` hitches); port `LARP_RT_HOLD_FRAMES` post-load-only RT hold (`#271`, preventing post-menu/Alt+Tab colour blotches & shadow loss); widen descriptor lock stripes + `LARP_DESCRIPTOR_PARK` (`#204`); skip double prewarm + cap warm-start preloads at `0.6x` budget; turn `Start+Select` menu chord off by default (`LARP_OVERLAY_PAD_CHORD`, `LMB v0.6.2` Pause/Map input-lag fix).
  - [x] **Step 1 (completed, 18 Dec 2026):** Added `LARP_DESCRIPTOR_PARK` toggle (default on) for descriptor-reader parking after bounded spin retries in `descriptor::read_record`, keeping existing parking behaviour by default while allowing controlled disable for contention bisecting.
  - [x] **Step 2 (completed, 18 Dec 2026):** Warm-start PSO prewarm now skips synthetic base+variant double-add from quad history and caps predicted prewarm growth to `60%` of the remaining keep-drawn budget (`pipeline/created.rs`), preserving real drawn-history retention while reducing startup over-prewarm pressure.
  - [x] **Step 3 (completed, 18 Dec 2026):** Re-verified existing defaults for crash-safe behavior: autosaves already run off-thread by default (`LARP_ASYNC_SAVES=1`), `View+Menu` overlay chord remains opt-in (`LARP_OVERLAY_PAD_CHORD=1` only), and RT hold rearm logic is post-load selective (`LARP_RT_HOLD_FRAMES`) to avoid menu-only visual side-effects.
- [x] **P1 · Packfile Cache (`cache-v06`, `vodka-rdna v1.4.2 #217` / `LMB v0.6.0`) & DirectStorage ZLIB Cache Carry-Over (`vodka v0.7.7 #2826`, `0%` shader rebuild):** Replaced shader/PSO loose-cache hot paths with packed-cache paths (`shaders.data/.index`, `blobs.data/.index`) while keeping compatibility fallbacks and existing persistent ZLIB cache behavior.
  - [x] **Step 1 (completed, 18 Dec 2026):** Switched DirectStorage worker scratch reuse (`dstorage.rs` `ScratchBuf`) to write-first uninitialized buffer reuse for file-read and zlib-intermediate scratch paths (`take_for_write`), removing per-request zero-fill on those fully-written buffers while preserving existing decode/output semantics.
  - [x] **Step 2 (completed, 18 Dec 2026):** Switched DirectStorage persistent-store hit scratch growth (`dstorage/store.rs` reader scratch) to write-first uninitialized length setup before `read_all_at`, removing zero-fill on enlarged cache-hit read buffers while preserving bad-record rejection/short-circuit checks.
  - [x] **Step 3 (audit, 18 Dec 2026):** Confirmed persistent DirectStorage ZLIB disk cache is already implemented (`dstorage::store` with `LARP_DSTORAGE_CACHE_GB`, `LARP_DSTORAGE_ZLIB_CAP_MB`, and `LARP_DSTORAGE_STORE_ZLIB` policy gates) and paired with short-lived RAM inflate cache (`dstorage::inflate_cache`), so no separate baseline port is pending for that sub-item.
  - [x] **Step 4 (audit, 18 Dec 2026):** Confirmed uninitialized-output decode handling is already in place where safe (`inflate_cache::inflate_uninit` with `libdeflate` `zlib_uninit`) and extended by this session’s write-first scratch/read-buffer changes, so this sub-item is now covered.
  - [x] **Step 5 (completed, 18 Dec 2026):** Added persistent pipeline-blob disk index sidecar (`blobs-index-v1.bin`) in `pipeline/blobs.rs` with atomic write/rename save and load-on-start fallback to directory scan, reducing cold-start metadata scan overhead for large blob caches while keeping existing blob validation/read paths unchanged.
  - [x] **Step 6 (completed, 18 Dec 2026):** Added packed shader-cache storage in `larp-pipeline` (`shaders.data` + `shaders.index`) with append-only index records, key lookup, hash verification, and decode-failure eviction path from `shader_cache.rs`.
  - [x] **Step 7 (completed, 18 Dec 2026):** Added packed pipeline-blob sidecar storage (`blobs.data` + `blobs.index`) in `pipeline/blobs.rs`, with startup index load, append-time packed writes, packed-read fallback in `read()`, and packed key inclusion in `on_disk()` warm-start checks.
- [x] **P1 · XMA Audio Carry-Over (`vodka v0.7.7 #1020`, `0%` shader rebuild):** Ported remaining XMA decoder-path improvements with 64-bit lookahead cache reuse and AVX2+FMA overlap fast path while preserving scalar fallback behavior.
  - [x] **Step 1 (completed, 18 Dec 2026):** Added cached 64-bit lookahead reuse in `larp-formats::xma::Bits` (`peek32`/`read`) to avoid repeated 8-byte reload/assemble work at the same bit-window byte offset.
  - [x] **Step 2 (completed, 18 Dec 2026):** Added runtime-gated AVX2+FMA `window_overlap` path in `xma.rs` with exact scalar fallback plus focused parity tests (`cached_lookahead_bits_match_reference_reads`, `avx2_fma_window_overlap_matches_scalar`).
- [x] **P1 · LLVM PGO Build Workflow (`vodka v0.7.7`) & Safe Shader/Visual Parity Carry-Over Audit (`0%` shader rebuild):** Added reproducible PGO build workflow and closed remaining parity carry-overs by code audit where current implementation already supersedes older checklist items.
  - [x] **Step 0 (audit, 18 Dec 2026):** `simplify_legacy_muls` and `dedup_discards` are already active in `larp-shader` optimizer by default (with opt-out diagnostics switches), so this track now focuses on PGO + remaining parity-safe shader fixes.
  - [x] **Step 1 (completed, 18 Dec 2026):** Added `tools/build-pgo.ps1` plus README build instructions for instrumented and profile-use release builds (`-Cprofile-generate`, `llvm-profdata merge`, `-Cprofile-use`) so one-time LLVM PGO capture/reuse is repeatable.
  - [x] **Step 2 (audit, 18 Dec 2026):** Verified parity carry-over fixes are already present in active translator paths: water local-light dark strips (`6f225b641c5b0708` handling), sun-tile missing-direct-light guard (`Rule::LanePairs` coverage in `by_hash/whole.rs`), empty-join skip (`LARP_JOIN_EDGES` default-on), and RT/shadow sync hashes (`559d9f0184e15fe3`, `a1bf269d5b19f025`) in current `larp-gpu`/`larp-shader` rulesets.
  - [x] **Step 3 (audit, 18 Dec 2026):** Kept existing replacement-shader/runtime guard behavior intact (no broad override retirement in code-only mode) to preserve visual/fps fidelity and avoid regressions without RX 6750 XT gameplay validation.
- [x] **Explicitly Excluded / Not Carrying Over (retired, decision kept):** NVIDIA-only `LateWarp` & BLAS compaction (`ka1qux`), RX 9000 `LARP_RAYREGEN` / RDNA 4 paths, `Auto -> XeSS FG` (we keep FG off), `LMB` `LARP_TILED_SHADOWS=stripped` & default `tree_tessellation_enabled=off` (violates visual parity rule).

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
- [x] **Gameplay (retired, superseded by newer parity backlog).** This Pass #7-specific free-roam check is superseded by the consolidated RDNA parity audits (`Pass 12` + open parity items below), so it is no longer tracked as a separate task.
- [x] **7B integration.** 4.7.4 source backport, VSync, sparse geometry slabs, bounded GPU heap retirement, adaptive unused mip cache, one managed streaming budget writer and peak DXGI telemetry. Preserve the custom launcher and Benchmark Baseline.
- [x] **Verify 7B performance.** Warm 34.495 FPS versus 36.13 on 7A. The repeat gave 34.515 FPS. See [benchmark history](benchmark%20history.md).
- [x] **7C profiling and preset checks.** Compare GPU zones, frame CSVs, normal priority, deferred lists off and two APU workers. Keep six above-normal translators and four audio workers. X Clarity reached 29.98 FPS warm at the 30 cap. See [the preset guide](pass7-review.md).
- [x] **7D / 7E / 7E.1.** Investigated 7D `X Clarity` DRED `0x887A0006` (`0x44992c000`), scrubbed dynamic texture SRVs in `descriptor/host.rs`, added DRED compaction move labels & widened per-list shadow/texture caches (`Ref7E1` warm `35.670 FPS`, `24.015 / 21.165` lows, `39.0995 ms` P99). Preserved verified `7E.1` (`A9CCE22E...`) as baseline & rollback.
- [x] **7F Priority 1 & Priority 2 implementation (`A4CD2653...`, `0%` shader cache rebuild).** Fixed `slotfree::finish_send` ordering (`WAITING.remove` before `slot_returning`/`view_slot_returning`, still before `push(slot)`), ported VODKA `PR #2414` (`descriptor::forget` -> `stage::retire_released`), and added non-consuming refusal decomposition + `GrowthReason` + mip-completion latency telemetry (`pager.rs`, `mips.rs`, `cardmem.rs`). Verified `1,087` lib tests + `3` D3D12 tests + `5` Python tests passing.
- [x] **7F validation & refusal diagnosis (`Ref7F`).** `Route 1 x 3` on `A4CD2653...` proved `100%` of `331,452` refusals were pure `budget` refusals (`room_* = 0`, `spin_waits = 0`, `mip_aborted = 0`, `no_room = 0`) caused by `auto::managed` subtracting a redundant `512 MiB` reserve on top of `Figures::target()`'s `~308 MiB` DXGI margin (`blocked_reserve_512m` across `334` frames while `headroom_mb = 263–497 MiB`). Warm mean `35.150 FPS`, `22.210 / 16.260` lows, `40.590 ms` P99.
- [x] **7G implementation & validation (`83768B81...`, `0%` shader cache rebuild, `Ref7G`):** Lowered `auto::managed` reserve from `512` to `MANAGED_RESERVE = 128 MiB` (`pager.rs`, `cardmem.rs`) and rebuilt `launcher2.ps1` presets (`Pristine`/`Refined` tiers, `FG=off`, `vignette=off`, `motion_blur=off`, `ANISOTROPY=16`, per-row `Lock 30 FPS` toggle via `EVEN_PACING=1`). **`Ref7G` (`Route 1 × 3`):** cut total refusals **`97.8%` (`331,452 -> 7,405`)**, kept `level = 0` (`0` pressure transitions vs `6` to `level 4`), grew `pool_budget_mb` up to `3,888 MiB`, and improved warm `Route 1` to **`36.010 FPS`** (`23.915 / 21.305` lows, `39.076 ms` P99, `12/112` `>=42 ms` seconds) vs `Ref7F` (`35.150 FPS`, `22.210 / 16.260`, `40.590 ms`, `20/112`) and `Ref7E1` (`35.670 FPS`, `24.015 / 21.165`, `39.0995 ms`).
- [x] **Gameplay stability on 7G (retired, superseded).** Superseded by newer Pass 12 crash-closure + VRAM/stability tracking; `7G` is no longer the active optimization baseline.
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
- [x] **7I-1 validation and recording workers (retired, superseded).** Worker/compaction scheduling follow-ups here are superseded by later Pass 9A/11/12 submission + contention work; keep future worker tuning under current P1 tracks only.
- [x] **7I-5 · Launcher follow-up (retired from optimization backlog).** Kept out of active optimization scope; this is tooling UX, not a current FPS/crash bottleneck.
- [x] **7I-6 · CPU codegen (Pass 9B rejected promotion).** Compared generic (`F416B9E5`) vs `-C target-cpu=znver5` (`0A390483`) in matched A/B/B/A + `Diag9B` (`Prep`/`MipEncode`). No reproducible frame-time or `prep_ms` gain (`33.585` vs `33.728` FPS); portable release retained.
- [ ] **7I-7 · Late texture availability.** Test bindless publication after fence history rollover and cancellation on slot reuse/free. Measure ownerless-view churn at capacity before changing eviction. See [More Better and Bogdy](pass8-review.md#source-audit).
- [x] **Separate visual experiment, shader rebuild possible (retired, merged).** Merged into the broader open parity audit items; avoid duplicate visual-check tasks.

## Pass #6 — 2026-12-15

- [x] **Repair the opt-in direct path.** Use the mapped pointer only with an idle submission and no pending stripe. Keep initial fill and unsafe writes queued. Serialize feed access in direct mode. Both experimental paths default off.
- [x] **Instrument transfers.** `BENCH_PROFILE=heap` records early/late drains, copy signals, tiles, mip stages, direct coverage, scatter eligibility and fallback counts. Separate scatter from warm pipeline identity. Verify mixed overlapping writes by GPU readback.
- [x] **6A control.** Archived log and profiles. Warm 35.66 FPS, 22.225 / 19.205 lows and 41.482 ms P99. 5,287 eligible batches across 80.9% of warm frames. See [benchmark history](benchmark%20history.md).
- [x] **Prepare 6B.** Added only `HEAP_SCATTER=1` and verified the 6A launcher backup. Direct stays off.
- [x] **Measure 6B.** All 5,206 eligible warm batches dispatched, covering 34.01% of recorded heap bytes. Warm 36.245 FPS, 23.035 / 21.075 lows, P99 41.3965 ms. See [benchmark history](benchmark%20history.md).
- [x] **6C direct only.** Warm 35.53 FPS, 23.83 / 21.33 lows and 39.5335 ms P99. Direct handled 11.21 GB across 3,123 warm frames. 5,719 queued batches remained eligible for scatter.
- [x] **6D combined.** Both paths handled bytes in 2,711 warm frames. 34.775 FPS, 23.395 / 20.095 lows and 39.5905 ms P99. 6C led on pacing and 6B on average FPS.
- [x] **6E direct only, profiling off.** Warm 35.77 FPS, 23.64 / 20.79 lows, 39.1555 ms P99. Keep as the pacing baseline. 6B still leads average FPS with profiling enabled.
- [x] **Check first-ride camera discrepancy (retired).** Retired as obsolete benchmark instrumentation debt from old 6D/6E runs.
- [x] **Visual verification (retired, merged).** Consolidated into current parity audit items to avoid duplicate checklists.
- [x] **Pass #7 streaming investigation (retired, superseded).** Superseded by Pass 9A/11/12 profiling and submission-path optimization findings.
- [x] **Check pipeline wait recurrence in 6C.** The 35.095 ms wait in 6B at second 26 did not recur. Longest measured 6C wait was 3.082 ms at second 50. Track separately from the mip bursts in seconds 26–29.
- [x] **Investigate streaming bursts (retired, superseded).** Covered by later mip/copy/queue profiling plus implemented submission fast paths.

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
- [x] **Trace hair IB consumers (retired, merged).** Merged into the broader open **Title Barriers & Hair IB Sync Audit** track to avoid duplicated investigation threads.
- [x] **Offline screening of #2511 and #2512** on 20 shaders. Nineteen conservative guard removals across four programs, including one reflection shader. Zero discard or output-arm removals. Keep both candidates outside the player while the live performance and image tests below remain open.
- [x] **Check visual parity separately (retired, merged).** Folded into the consolidated open RDNA visual-parity audit backlog.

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
- [x] **P0 · Guarded `NonUniform` Waterfalls (`3cf39f4495b908d0`, `e06a21f3cea46973` — Worklist #2, retired):**
  - Retired after audit: remaining `nonUniformIndex = true` `createHandleFromHeap` sites are sentinel-guarded and intentionally preserved for correctness; no safe optimization delta remained without risk.
- [ ] **P1 · Shadow Shader `191ecaed66eea3b1` (`CS_ShadowRenderTiledCascades`, `1.29–2.55 ms/f`):**
  - Audit replacement HLSL (`shaders/replace/191ecaed66eea3b1.compute.hlsl`) for RDNA 2 Wave64 register pressure & view lookups.
- [x] **P2 · Safe AMD `FAST_FP` (`0x19`, no `nnan`/`ninf`) (`vodka-rdna v1.4.0`, retired):**
  - Retired under the strict parity rule: not carried as an optimization target for this branch.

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
- [x] **P0 · Unwrap Safe `v_mul_legacy_f32` Zero Guards (`vodka PR #2511`, `simplify_legacy_muls`, retired):** Retired as already implemented and active by default in the optimizer (with diagnostic opt-out), so no pending port remains here.
- [x] **P1 · Deduplicate `dx.op.discard` & Dead `storeOutput` Arms (`vodka PR #2512`, `dedup_discards`, retired):** Retired as already implemented and active by default in the optimizer (with diagnostic opt-out), so no pending port remains here.
- [ ] **P2 · Heap Byte-Offset Views (`larpcity PR #6846` / `#6847`):** Read heap word bytes 4/8/12 bytes into a unit and name byte-offset buffer views off 16 in heap view.

#### CPU Prep, Scheduling & Barrier Stalls (`larp-gpu` / `larp-hle` — zero shader cache rebuild)
- [x] **P0 · Scoped Barriers & Enhanced Buffer Barriers (`vodka v0.7.3/v0.7.4` `VODKA_SCOPED_BARRIERS=1` / `#2554`, retired):**
  - Retired as a primary carry-over target for this branch: scoped variant remains optional/guarded while stability-safe defaults and later Pass 12 optimizations were prioritized.
- [x] **P0 · Submission Planner & Command List Prep (`vodka #2478`, `#2469`, `#2450`, `#2440`, `#2473`, retired):**
  - Retired as superseded by the completed Pass 12 CPU/GPU submission fast-path bundle (staged memo/caches, thin-list short-circuiting, batched remakes, copy batch/path reductions).
- [x] **P0 · Translator Priority, Copy-Queue & Bench Overhead Cleanup (`list/thin.rs`, `host.rs`, `ride.rs`):**
  - Implemented `PriorityMode::Demand` (`list/thin.rs`, opt-in via `LARP_THIN_PRIORITY=demand`; reverted default back to `Above` in Pass #5B per `VODKA PR #2352` after Pass #5 recorded worse lows on 6C/12T), per-submission `copy_send` `PendingCopy` coalescing (`host.rs`), `mips_send` `MIPS_SCRATCH` + push-time upload-buffer dedup (`host.rs`), and opt-in `LARP_BENCH_PROFILE=1` (`ride.rs`). (Already present: `LARP_HEAP_DIRECT` scaffolding with a mapping disconnected until Pass #6, `runtime.rs` EcoQoS disable, `sendprep #2478`, `Root::Short #2473`, `pager.rs` deferred cold `VirtualFree`, `rt.rs` `publish_builds`.)
- [x] **P1 · Further Worker & Sync Tuning (`vodka v0.7.4`):**
  - [x] **Step 1 (completed, 18 Dec 2026):** Added a second commit-headroom recheck immediately before worker claims in `pipeline/make.rs` (queue-lock release/reacquire around forced `wait_for_commit`), closing the stale-check window that could let a worker claim work just after memory dropped under the commit guard.
  - [x] **Step 2 (completed, 18 Dec 2026):** Added `LARP_LAZY_PIPELINES=1|0|auto` (`auto` default) with low-memory lazy default gating (`<=24 GiB` installed RAM) so startup defaults to `LARP_PIPELINE_HOLD=drawn` only on constrained hosts, keeping existing `all` behavior by default on higher-memory systems.
  - [x] **Step 3 (completed, 18 Dec 2026):** Added `LARP_LAZY_ONLY=1` startup mode: skip listed/background startup queueing and creation-time queueing, and queue strictly on first draw/dispatch asks (with family prefetch disabled in this mode) to reduce startup pressure.
  - [x] **Step 4 (completed, 18 Dec 2026):** Added conservative shader MEMFENCE pass bit (`32768`) in `larp-shader` and gated barrier coalescing behind it (still on by default through `ALL`), with test updates for explicit pass coverage.
  - [x] **Step 5 (retired, superseded):** Separate mip-tail donor reuse is already functionally covered by current mip handling (`mips.rs`) via exact kept-texture reuse (`Store::find`) and retained-level card-copy reuse from shown textures (`complete` + `retained_levels`); partial-tail donor reuse across different `first` levels is not safely actionable in this branch’s all-or-nothing read contract without front-end read-shaping changes.
- [x] **P1 · Remaining upstream carry-overs (`skuza-oss/vodka#1270/#3348`, `vodka-rdna #299/#300/#301/#306`, code-only):**
  - [x] **Step 1 (completed):** Startup shader pre-translation (`#1270`) added with `LARP_STARTUP_PRETRANSLATE` guard, unique-shader startup queueing, warm-cache short-circuiting, and manifest/list safeguards so only runtime-safe paths are touched.
  - [x] **Step 2 (completed):** Host-list reset/close hardening from `#3348`: clean-reset fast path (`draw::State::reset_clean`, `list::State::fresh_state`) plus eager-close default with `LARP_DEFER_CLOSE=1` opt-in fallback.
  - [x] **Step 3 (completed):** Fence wait hardening (`#306`) unified through `host/fence_wait.rs` with stale-wake handling, event-register fallback polling, timeout consistency, and explicit device-removed fail-closed checks.
  - [x] **Step 4 (completed):** Deferred-slot return pacing (`#299`) added via `slotfree/pace.rs` and `LARP_SLOT_PACE` soft per-frame budget; preserves ordering/overflow safety and keeps default behavior unchanged when off.
  - [x] **Step 5 (completed):** Mip maker/store optional reuse controls (`#300/#301`) added behind `LARP_MIP_BURST` and `LARP_MIP_REUSE`, tied to live card-memory headroom (`cardmem::growth_room`) and short keep-protection windows, with default-off behavior to avoid baseline fidelity/FPS risk.

#### VRAM Leakage, Pool Fragmentation & Streaming (`larp-gpu` — zero shader cache rebuild)
- [x] **P0 · Long-Session VRAM Creep & Sparse Geometry Heaps (`vodka #2358`, `#2375`, `#2457`, `#6865`, `#6852`, retired):**
  - Retired as a standalone carry-over bucket: key optimization intents are now covered by existing sparse geometry heap split (`CardGeometry`) plus completed Pass 12 VRAM/copy controls; remaining runtime proof stays under active memory-pressure/parity validation items.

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
