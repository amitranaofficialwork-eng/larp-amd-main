# Benchmark History — RX 6750 XT

Persistent log of benchmark runs, hardware/software configuration, settings, and telemetry for tracking RX 6750 XT (RDNA 2) optimization progress.

---

## Reference System Profile

| Component | Details |
|---|---|
| **GPU** | AMD Radeon RX 6750 XT (`1002:73df`, RDNA 2 / RX 6000, `vram_mb = 12242`) |
| **AMD Driver** | `32.0.21045.29003` (`byte_offset_views=false`, `native_half=false`, `native_half_ops=true`, `native_min_max=true`) |
| **CPU** | AMD Ryzen 5 9600X (12 logical threads `0-11`) |
| **System RAM** | 31.1 GB (`5200 MT/s` — system does not boot above `5200 MT/s`, keep at `5200 MT/s`) |
| **OS** | Windows 11 26H2 (build `26300.10248`) |
| **Game Build** | Xbox Series X `1.0.2.1` (`b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93`) |

---

## Baseline #1 — `2026-12-14` (`1080p` Series X, Wave64, `003f7f1`)

### Build & Config
* **LARP Commit / Build:** `003f7f1` (`Right-size 12 GB texture heap slabs and enable periodic idle compaction`, `VODKA-BUILD-ID:dev`)
* **Console:** Xbox Series X
* **Shader Replacements (`shader_replace`):** `87` usable from `bin\shader-replace` (`64` with structure views, `5` with interface, `0` refused)
* **`launcher.ini`:**
  * `x`
  * `hdr = on`
  * `advanced = NO_MODS=1; DISPLAY_SIZE=1920x1080`
* **`settings.ini` (`11` of `106` set):**
  * `resolution = 1920x1080` (`upscaler = Game Default (TAAU)`, `upscaler_sharpening = 0.5`)
  * `frame_rate = 60`, `borderless = on` (swap chain `3840x2160` HDR10 @ `400.0` nits max)
  * `antilag2 = on`, `global_illumination_quality = medium`
  * `depth_of_field = off`, `vignette = off`, `motion_blur = off`, `first_person = off`
* **Key Runtime Options:**
  * `wave_lanes`: `default` -> **`64` lanes (Wave64)**
  * `compile_threads`: `8` (`workers = 8`)
  * `join_wake`: `1` (`mark 12 ms`)
  * `defer_lists`: `1` (`6` threads, `above normal`)
  * `async_compute`: `1`
  * `LARP_STREAM_AUTO`: `3600–4080 MB` (`own_mb = 6236`)
  * `texheap`: `top block 64 MiB`

### Results (Route 1)

| Run (`UTC`) | Warmth | Duration / Frames | Avg FPS | 1% Low | 0.1% Low | Min / Max FPS | Median ms | P99 ms | Longest Frame |
|---|---|---|---|---|---|---|---|---|---|
| `2026-12-14 17:43` | 1st run (some cold pipeline checks) | `60.3 s` / `2,412` | **`40.01`** | `19.47` | `11.64` | `9.87` / `102.04` | `24.911 ms` | `40.371 ms` | `101.33 ms` (@ `10.99 s`) |
| `2026-12-14 17:44` | 2nd run (warm) | `56.6 s` / `2,168` | **`38.31`** | `24.10` | `20.78` | `20.39` / `72.89` | `25.870 ms` | `38.154 ms` | `49.04 ms` (@ `30.99 s`) |
| **Launcher 2-Run Avg** | — | `2` runs | **`39.2`** | `21.8` | `16.2` | — | — | — | — |

### Telemetry & Bottleneck Notes (`play.log`)
* **GPU-bound:** GPU queue occupancy stayed at **`87%–100%`** throughout both rides (`waiting for the GPU = 0.0 ms`), `dropped per frame = 0`.
* **CPU submission prep (`preparing`):** `3.0–6.5 ms/frame` (typically `4.7–6.5 ms/frame` across `6,038–9,093 draws/frame`).
* **Pipeline waits:** Mostly `0.0 ms` once warm, with occasional `0.7–10.1 ms` checks and one `70.3 ms` wait during Run 1.
* **VRAM & Heap Compaction:** Peak `card_mb = 9,677 MB` (`budget_mb = 10,255 MB`, `target_mb = 9,935 MB`); `heaps_mb = 1,536–1,824 MB`, compaction `moved = 192` (`moved_mb = 16`), **`refused = 0`**, **`no_room = 0`**.
* **System Warnings Still Present:**
  1. **Pagefile / Commit Limit:** Commit hit **`37.1 of 37.9 GB`** (`[advisor] RAM plus page file is 37 GB; the run commits about 40 GB`). Windows pagefile needs to be set to **System managed**.
  2. **RAM Speed:** `5200 MT/s` reported vs `5600 MT/s` rated (XMP/EXPO off in BIOS).
* **Other Log Events:**
  * `LARP_JOIN_WAKE=1`: `8,899–10,651` joins / 30 s, mean `1.34–1.90 ms`.
  * `LARP_DRIVER_CACHE_TRIM`: Look 1 took `2,584 ms` (`17:43:01`), Look 2 took `2,703 ms` (`17:44:04`).

---

## Baseline #2 — `2026-12-14` (`1080p` Series X, **Wave32** `wave_lanes = 32`, `003f7f1`)

### Changes vs Baseline #1
* Windows page file set to **System managed**
* `options.ini`: `wave_lanes = 32` (`LARP_HOST_MAX_WAVE=32`, 32-lane waves)
* RAM kept at `5200 MT/s`

### Results (Route 1)

| Run (`UTC`) | Warmth | Duration / Frames | Avg FPS | 1% Low | 0.1% Low | Min / Max FPS | Median ms | P99 ms | Longest Frame |
|---|---|---|---|---|---|---|---|---|---|
| `2026-12-14 18:59:23` | 1st run | `59.5 s` / `2,330` | `39.16` | `18.31` | `11.01` | `9.28` / `139.96` | `25.372 ms` | `44.082 ms` | — |
| `2026-12-14 19:00:28` | 2nd run (warm) | `56.6 s` / `2,097` | **`37.03`** | `23.00` | `18.28` | `15.69` / `115.85` | `26.690 ms` | `40.024 ms` | — |
| `2026-12-14 19:01:35` | 3rd run (warm) | `56.6 s` / `2,102` | **`37.13`** | `22.98` | `20.08` | `18.79` / `79.06` | `26.643 ms` | `40.482 ms` | — |
| **Launcher 3-Run Avg** | — | `3` runs | **`37.8`** | `21.4` | `16.5` | — | — | — | — |

### Verdict: **REJECTED (`wave_lanes = 32` regresses both FPS & visual parity on RX 6750 XT)**
* **Performance vs Wave64 (warm):** `-1.18 to -1.28 fps` slower (`37.03–37.13 fps` vs `38.31 fps`, median `+0.77 to +0.82 ms/frame`), worse 1% lows (`22.98–23.00` vs `24.10`) and 0.1% lows (`18.28–20.08` vs `20.78`), plus long cold shader/pipeline build on first start.
  * Codebase cause ([crates/larp-shader/src/emit/lower.rs](file:///c:/Users/amitk/Downloads/larp-amd-main/crates/larp-shader/src/emit/lower.rs#L3802-L3840), [buffer_tests.rs](file:///c:/Users/amitk/Downloads/larp-amd-main/crates/larp-shader/src/emit/buffer_tests.rs#L927-L938)): console Wave64 compute shaders with cross-half ops or LDS sharing get split into pairs of Wave32 waves with LDS exchange/extra barriers and fall back to non-uniform descriptor indexing.
* **Visual corruption:** Entire benchmark showed large jagged rectangular tile blocks across bright buildings, shadows, sky, and road lighting.

---

## Profiling Run #1 — `2026-12-14 19:42 UTC` (`diagnostics` + `LARP_GPU_TIMING=1`, Route 1, Wave64)

> Note: `6.4 fps` (`4.9` 1% low, `4.7` 0.1% low) is **not** a speed benchmark — `LARP_GPU_TIMING=1` runs every command list synchronously with timestamp readbacks. Used strictly to identify top per-shader GPU costs on RX 6750 XT (`1920x1080` TAAU, `1280x720` internal, `lanes = 64`).

### Card Time Summary (`19:43:38`–`19:44:05`, `54.4–64.3 ms` serial timed total/frame)
* **RT BVH walks total (`bvh`):** `2.5–4.8 ms/frame`
* **Host-memory penalty (`by where commands' buffers live`):** `pcw = 0.0 ms`, `pcb = 0.0 ms`, `mapped = 0.0 ms`, `strides-pc = 0.0 ms`; `dir-card = 0.7–1.4 ms`, `faults-pc = 0.7–1.4 ms`

### Top GPU Consumers (RX 6750 XT, Route 1)

| Rank / Type | Shader / Command | Card ms / frame | Cmds / frame | Longest single cmd | Notes |
|---|---|---|---|---|---|
| Compute | `48426bae580a080c` | `0.39 – 7.62 ms` | `0.1 – 0.9` | **`22.18 ms`** | Tiny `8x1x1`–`36x1x1` dispatch, SRV `0x6000` -> UAV `0x200000` |
| Sync | `title barriers` | `4.12 – 5.65 ms` | `611 – 725` | `9.87 ms` | Title barrier groups |
| Compute | `3cf39f4495b908d0` | `0.64 – 3.35 ms` | `65 – 80` | **`13.52 ms`** | Heap-indexed buffers (`0x28fff20` / `0xae00000` -> `0x2400000` UAV) |
| Compute | `e06a21f3cea46973` | `0.51 – 3.35 ms` | `15.7 – 23.6` | **`13.13 ms`** | Same buffer set as `3cf39f4495b908d0` |
| Compute (Replace) | `191ecaed66eea3b1` | `1.29 – 2.55 ms` | `1.0` | `5.21 ms` | `CS_ShadowRenderTiledCascades_9945271c_Wrapped` ([HLSL](shaders/replace/191ecaed66eea3b1.compute.hlsl)) |
| Compute | `39f0e9aeb156a61c` | `1.09 – 1.70 ms` | `1.0` | `3.07 ms` | Worklist #1 target (256 VGPR / scratch spill / repeated heap lookup) |
| Mesh + Pixel | `0a2ea81ca59d6510` + `19acd330dacc8f32` | `1.25 – 1.90 ms` | `185 – 280` | `1.08 ms` | Main G-buffer pass (`1280x720`, 6 targets) |
| Compute (RT BVH) | `3592426e3e9142d8` (`Primary_GatherVBuffer_WithFar`) | `0.48 – 1.74 ms` | `1.0` | `2.88 ms` | Ray tracing BVH traversal |
| Compute (GI) | `a53a7977fe762268` (`indirect_light_probes:CS_IrradianceCache_Shade_823aad37_Wrapped`) | `0.46 – 1.64 ms` | `2.0` | `5.28 ms` | `299 KB` DXIL, `2,348` `v_mul_legacy_f32` guards, `707` raw loads |
| Mesh + Pixel | `da22b2adfd4f76d3` + `d4f7cbbbf181e452` | `1.19 – 1.38 ms` | `6.7 – 21.1` | `1.54 ms` | G-buffer pass |
| Mesh + Pixel | `a6a6702e5c2a8ba9` + `43fc2af1f70920f1` | `~1.35 ms` | `44.8` | `0.68 ms` | Uses `LARP_NO_LIVE_QUADS` |
| Compute (RT BVH) | `b58eb3ca6ee46427` (`IrradianceCache_GatherVBuffer_WithFar`) | `0.53 – 1.21 ms` | `1.0` | `3.13 ms` | Ray tracing BVH traversal |
| Compute (RT) | `6d7fe7745ab9c6d8` | `0.60 – 1.16 ms` | `2.0` | `1.94 ms` | Address-indexed reads (`dir-card` / `faults-pc`) |
| Mesh + Pixel | `b7a81f5b96f4ca93` + `43e24028d4a1faef` | `0.65 – 1.21 ms` | `205 – 287` | `1.51 ms` | G-buffer pass |

---

## Optimization Pass #1 — 2026-12-15 (Shader Compiler & Descriptor Heap Cleanup)
**Source changes:** `crates/larp-shader/src/emit/bitcode/opt.rs` (deployed to `E:\Archives\larp-amd-4.7.3 - Amit\bin\larp.exe`, SHA-256 `d1bc3432747bd983136555950dbf73d84673b522608a88a6b281c0c59656899c`)

### Changes Implemented (1:1 Visual Parity Preserved)
1. **Constant `waveReadLaneFirst` folding (Pixel shaders):**
   - `fold_idiom()` / `fold_uniform_wave_reads()` now fold `dx.op.waveReadLaneFirst(V::Const(_))` to the literal constant even when `keep_first_lane == true`, removing redundant constant-sampler `waveReadLaneFirst` calls and duplicate sampler handles while leaving dynamic `waveReadLaneFirst` + `createHandleFromHeap` handles local per block (`hoist_heap_handles()` keeps `b == 0` guard and does not hoist/reuse dynamic `keep_first_lane` reads across branches, avoiding the RX 6000 `0x887A0006` view-heap fault hit in `59b1ba494f18c894` / list 24–30).
2. **Post-descriptor trivial `Op::Phi` collapse & uniform `createHandleFromHeap` reuse (Compute shaders):**
   - Added `collapse_trivial_phis()` after `place_descriptors()` / `narrow_raw_loads()`, passed `FOLD` in late `merge()`, and re-ran `fold_uniform_wave_reads()` + `merge()`.
   - Narrowed `heap_index_kinds()` `NON_UNIFORM_INDEX` isolation via `get_dimensions_handles()` specifically to `dx.op.getDimensions` handles (`amdxc64.dll+0x861b9f`), allowing provably uniform `createHandleFromHeap(..., nonUniform=true)` handles to safely reuse an existing dominating `(index, is_sampler, nu=false)` handle.
3. **Live-block iteration fix:** Changed `wave_uniform_set()` and `fold_uniform_wave_reads()` to iterate live blocks (`&self.blocks`) instead of `0..self.insts.len()`, preventing stale-function panics after `drop_unused_functions()`.

### Offline Verification & DXIL / D3D12 PSO Comparison (`Wave64`, RX 6750 XT)
- Unit tests: `cargo test -p larp-shader --lib` (`206 passed; 0 failed; 11 ignored`), `cargo test -p larp-gpu --lib` (`503 passed; 0 failed; 30 ignored`)
- Top-8 shader validation & D3D12 PSO compile test (`larp.exe translate --validate --pipelines` + `prepare-shaders`): `8 / 8` validated and compiled (`2/2` pixel, `6/6` compute):
  - `39f0e9aeb156a61c` (`CS_ScreenProbes_ActivateRays`): DXIL `113,324 -> 111,728 B`, `createHandleFromHeap` **`66 -> 39`** (`-41%`), `phi` **`517 -> 475`** (trivial `22 -> 0`)
  - `19acd330dacc8f32` (`PS_VehicleLiveryOffDetailMapsOffDeferred`): DXIL `126,351 -> 125,067 B`, `createHandleFromHeap` **`180 -> 160`**, `waveReadLaneFirst` **`173 -> 149`**
  - `d4f7cbbbf181e452` (`PS_TexturedDeferred`): DXIL `131,799 -> 128,259 B`, `createHandleFromHeap` **`253 -> 196`**, `waveReadLaneFirst` **`225 -> 163`**
  - `a53a7977fe762268` (`CS_IrradianceCache_Shade`): DXIL `299,088 -> 299,076 B`, `createHandleFromHeap` `71 -> 70`

### Results (Route 1, `1080p` Series X, Wave64, `2026-12-14 22:08–22:11 UTC`)

| Run (`UTC`) | Warmth | Duration / Frames | Avg FPS | 1% Low | 0.1% Low | Min / Max FPS | Median ms | P99 ms | Longest Frame |
|---|---|---|---|---|---|---|---|---|---|
| `2026-12-14 22:08:57` | 1st run (warmed on entry) | `56.6 s` / `2,215` | **`39.12`** | `24.93` | `21.51` | `20.30` / `127.51` | `25.504 ms` | `37.328 ms` | `49.3 ms` (@ `27 s`) |
| `2026-12-14 22:10:02` | 2nd run (warm) | `56.6 s` / `2,138` | **`37.77`** | `23.63` | `19.70` | `18.44` / `104.74` | `26.309 ms` | `38.540 ms` | `54.2 ms` (@ `7 s`) |
| `2026-12-14 22:11:07` | 3rd run (warm) | `56.6 s` / `2,131` | **`37.65`** | `23.29` | `19.40` | `18.46` / `76.73` | `26.357 ms` | `38.884 ms` | `54.2 ms` (@ `29 s`) |
| **Launcher 3-Run Avg** | — | `3` runs | **`38.2`** | `24.0` | `20.2` | — | — | — | — |

### Verdict: **STABLE (0 crashes), NO MEASURABLE FPS GAIN YET (~flat vs Baseline #1)**
* **Stability:** Fixed the earlier `0x887A0006` view-heap regression cleanly (`exit 0`, `0` dropped draws, `0.0 ms` pipeline waits during rides).
* **FPS comparison vs Baseline #1 (`38.31 fps` warm / `25.870 ms` median):**
  * Run 1 (`39.12 fps`, `24.93` 1% low, `21.51` 0.1% low) had better lows than Baseline #1 Run 1 (`40.01 fps`, `19.47` 1% low), while warm Runs 2–3 (`37.77 / 37.65 fps`, `26.31–26.36 ms` median) landed **`-0.54 to -0.66 fps`** (`+0.44 to +0.49 ms`) below Baseline #1 Run 2 (`38.31 fps`).
  * **Telemetry difference in `play.log`:** Desktop DXGI `budget_mb` was **`9,627–9,652 MB`** (vs `10,255 MB` during Baseline #1 — ~600 MB less available VRAM), triggering `card_over=true` and `streaming pressure` level 1–2 at `22:11:12` (`moved = 3,120`, `dropped = 8,885`, `no_room = 3`), with GPU queue busy `86%–100%` (`6,197–10,062` draws/frame).
  * **Why Pass #1 wasn't enough by itself:** Folding constant sampler `waveReadLaneFirst`s and cleaning `39f0e9aeb156a61c` (`1.1–1.7 ms/f` total) did not materially change total frame time because the top GPU bottlenecks remain untouched (`48426bae580a080c` `0.39–7.62 ms/f`, `title barriers` `4.12–5.65 ms/f`, `3cf39f4495b908d0` + `e06a21f3cea46973` `1.2–6.7 ms/f`, `191ecaed66eea3b1` `1.29–2.55 ms/f`, `a53a7977fe762268` `0.46–1.64 ms/f`).

---

## Optimization Pass #2 — 2026-12-15 (Shader Cleanup, Slab Unlock, VRAM & Opt-In DCC/HTILE)
**Source changes:**
- `larp-gpu`: [ownedslab.rs](file:///c:/Users/amitk/Downloads/larp-amd-main/crates/larp-gpu/src/ownedslab.rs), [cardmem.rs](file:///c:/Users/amitk/Downloads/larp-amd-main/crates/larp-gpu/src/cardmem.rs), [barriers.rs](file:///c:/Users/amitk/Downloads/larp-amd-main/crates/larp-gpu/src/barriers.rs), [host.rs](file:///c:/Users/amitk/Downloads/larp-amd-main/crates/larp-gpu/src/host.rs), [dlssfg.rs](file:///c:/Users/amitk/Downloads/larp-amd-main/crates/larp-gpu/src/dlssfg.rs), [texture.rs](file:///c:/Users/amitk/Downloads/larp-amd-main/crates/larp-gpu/src/texture.rs), [passrec.rs](file:///c:/Users/amitk/Downloads/larp-amd-main/crates/larp-gpu/src/passrec.rs), [manifest.rs](file:///c:/Users/amitk/Downloads/larp-amd-main/crates/larp-gpu/src/pipeline/manifest.rs)
- `larp-shader`: [opt.rs](file:///c:/Users/amitk/Downloads/larp-amd-main/crates/larp-shader/src/emit/bitcode/opt.rs)

### Changes Implemented (1:1 Visual Parity Preserved, `wave_lanes = 64`)
1. **Same-predicate diamond fusion (`thread_same_pred_joins` in `opt.rs`):**
   - Fuses consecutive `CondBr(c, ...)` hammocks sharing the exact same SSA predicate `c` (`E -> ... -> M -> ... -> J`), remapping `M`'s phis and cloning tiny pure `M` bodies onto the non-empty arms while updating `J`'s incoming phis.
   - Allows `merge` to deduplicate guarded `createHandleFromHeap` lookups and eliminate redundant branches across sequential guarded regions without hoisting non-uniform handles speculatively.
2. **Exact IEEE `v_mul_legacy_f32` guard cleanup & bit-level `FAbs` folding (`opt.rs`):**
   - Constant-folds `dx.op.unary.f32(6 /* FAbs */, Const)` unconditionally via sign-bit mask (`0x7fff_ffff`), keeping `FAbs(FAbs(x))` strict-gated.
   - Collapses `fcmp oeq/one(FMin(|K|, |x|), ±0.0)` -> `fcmp oeq/one(x, ±0.0)` for finite non-zero `K` (exact across `+0`, `-0`, denorms, `±Inf`, and `NaN`).
   - Collapses `select(fcmp oeq(x, ±0.0), +0.0, K * x)` -> `K * x` when `K > 0.0` is finite and `x` is a `UiToFp` conversion (guaranteed finite `>= +0.0`).
3. **Off-lock `ownedslab` heap drops (`ownedslab.rs`, `Vodka-RDNA` `#78` / `larpcity #6276`):**
   - Releases `SLABS` and `SHARED` mutexes before dropping replaced `ID3D12Heap` objects (`p.gone`), preventing driver `Release()` stalls during buffer placement.
4. **Opt-in DCC / HTILE `LAYOUT_SHADER_RESOURCE` preservation (`LARP_KEEP_SRV_LAYOUT=1`, `Vodka-RDNA #78`):**
   - Zero shader-cache invalidation (`RUNTIME_ONLY`). Default off for zero baseline risk; when `LARP_KEEP_SRV_LAYOUT=1` is set in `launcher.ini`, preserves `LAYOUT_SHADER_RESOURCE` on read transitions and brackets in-list copy readers (`dlssfg::dispatched`, `texture::alias`, `passrec`) via `bracket_in_list` / `HostList::layouts_for_read_copy`.
5. **12 GB OS-Budget VRAM Protection (`cardmem.rs`):**
   - Adds `card_past_budget` (`used > budget`) to `Pressure::step`, keeping `CARD_OVER_MOST = 2` when only `used > target` while allowing pressure to step gently to `3` (leaving nearest band 3 at `1` instead of `2` and avoiding band 4) if actual OS DXGI VRAM budget is exceeded, helping prevent WDDM PCIe paging collapses on long sessions.

### Offline Verification (`2026-12-15`, Wave64 RX 6750 XT)
- Unit tests:
  - `cargo test -p larp-gpu --lib`: **`506 passed; 0 failed; 30 ignored`**
  - `cargo test -p larp-shader --lib`: **`207 passed; 0 failed; 11 ignored`** (including `every_pass_leaves_what_random_programs_store`)
- Top-8 shader validation & D3D12 PSO compile (`compare_after.py`, cumulative vs original pre-Pass #1 baseline):
  - `39f0e9aeb156a61c`: DXIL `113,324 -> 110,272 B`, `lines 15,786 -> 15,561`, `heap 66 -> 39`, `phi 517 -> 475`
  - `a53a7977fe762268`: DXIL `299,088 -> 286,872 B` (**`-12,216 B`**), `lines 33,401 -> 32,421`, `heap 71 -> 70`, `phi 1,391 -> 1,328`
  - `3cf39f4495b908d0`: DXIL `36,180 -> 35,272 B`, `lines 4,090 -> 3,954`, `heap 23 -> 21`, `FAbs 176 -> 160`, `FMin 141 -> 131`, `CondBr 74 -> 68`, `phi 269 -> 250`
  - `e06a21f3cea46973`: DXIL `24,660 -> 24,100 B`, `lines 2,877 -> 2,801`, `heap 21 -> 19`, `FAbs 122 -> 108`, `FMin 92 -> 83`, `CondBr 53 -> 49`, `phi 182 -> 177`
  - `48426bae580a080c`: DXIL `3,956 -> 3,840 B`, `lines 302 -> 293`
  - `191ecaed66eea3b1`: DXIL `98,480 -> 93,564 B`, `lines 11,377 -> 10,937`, `phi 601 -> 577`
  - `19acd330dacc8f32`: DXIL `126,351 -> 116,047 B` (**`-10,304 B`**), `lines 13,662 -> 12,763`, `heap 180 -> 160`, `wrlf 173 -> 149`, `phi 681 -> 613`
  - `d4f7cbbbf181e452`: DXIL `131,799 -> 122,411 B` (**`-9,388 B`**), `lines 13,159 -> 12,481`, `heap 253 -> 196`, `wrlf 225 -> 163`
  - All `8 / 8` validated and built D3D12 PSOs (`rc=0`).
- Full `D:\GTA VI\shaders.rpf` `larp.exe translate --validate`: `26,084` translated of `26,084`; `14,244 / 14,247` VP, **`2,677 / 2,677` compute**, `8,694 / 8,765` mesh validated (`0` new validation failures).

### Results (Route 1, `1080p` Series X, Wave64, `2026-12-15 04:50–04:52 UTC`, `LARP_KEEP_SRV_LAYOUT` unset)

| Run (`UTC`) | Warmth | Duration / Frames | Avg FPS | 1% Low | 0.1% Low | Min / Max FPS | Median ms | P99 ms | Longest Frame |
|---|---|---|---|---|---|---|---|---|---|
| `2026-12-15 04:50:23` | 1st run (post-translation cold checks) | `60.2 s` / `2,392` | **`39.75`** | `19.99` | `13.35` | `9.83` / `104.46` | `25.026 ms` | `40.890 ms` | `101.68 ms` (@ `11.54 s`) |
| `2026-12-15 04:51:28` | 2nd run (warm) | `56.6 s` / `2,116` | **`37.37`** | `23.39` | `18.33` | `17.10` / `298.09` | `26.541 ms` | `38.647 ms` | `58.47 ms` (@ `34.45 s`) |
| `2026-12-15 04:52:33` | 3rd run (warm) | `56.6 s` / `2,138` | **`37.75`** | `23.65` | `20.83` | `18.02` / `172.88` | `26.300 ms` | `38.916 ms` | `55.50 ms` (@ `51.07 s`) |
| **Launcher 3-Run Avg** | — | `3` runs | **`38.3`** | `22.3` | `17.5` | — | — | — | — |

### Telemetry & Verdict (`play.log`): **STABLE (`exit 0`, `refused = 0`), FPS STILL FLAT (~Baseline)**
* **Stability & VRAM:** `exit 0`, **`0` dropped draws**, `no_room = 0`, `refused = 0`, `level = 0` throughout (`budget_mb = 10,538–10,543 MB`, `target_mb = 10,209–10,214 MB`, peak `card_mb = 9,505 MB` vs `9,677 MB` in Baseline #1). `PC memory the driver counts for the card = 1.1 GB`; commit reached **`42.1 of 43.4 GB`**.
* **Pipeline & Submission Metrics:** Warm GPU occupancy `93%–97%` (`6,005–7,402` draws/frame, `4.2–6.2 ms` CPU preparing, `0.0 ms` waiting for GPU). Run 3 still saw 2 minor pipeline waits (`48.9 ms` across 3 waits + `9.0 ms`, longest `26.7 ms` — `2,690 + 12` graphics / `1,399` compute pipelines alive).
* **FPS comparison vs Baseline #1 (`38.31` warm / `25.870 ms` median) & Pass #1 (`37.65–37.77` warm / `26.31–26.36 ms`):**
  * Warm Runs 2–3 (`37.37–37.75 fps`, `26.30–26.54 ms` median) landed flat against Pass #1 and `~0.5–0.9 fps` below Baseline #1 (`~2–3%` run-to-run variance).
  * **Why FPS hasn't jumped yet:**
    1. `LARP_KEEP_SRV_LAYOUT=1` (DCC/HTILE compression) was **not** enabled during this run (`launcher.ini` only has `LARP_NO_MODS=1; LARP_DISPLAY_SIZE=1920x1080`).
    2. In `3cf39f4495b908d0` + `e06a21f3cea46973`, Pass #2 eliminated `2` redundant `createHandleFromHeap` calls per shader (`23 -> 21`, `21 -> 19`), leaving the main **`10x` `%301` (`%290` `NonUniform` handle)** guarded chain untouched.
    3. The two biggest external GPU opportunities — **`LARP_CONSTANT_ROOT_SRV` / `larpcity #6874` (`-6.31 ms/f` reported upstream)** and **barrier / copy-bandwidth reductions (`LARP_KEEP_SRV_LAYOUT=1` on RDNA 2)** — were not yet active.
* **Run 4B (`larp.exe` Pass #2 + `LARP_KEEP_SRV_LAYOUT=1`, `2026-12-15 05:00–05:02 UTC`):**

| Run (`UTC`) | Warmth | Duration / Frames | Avg FPS | 1% Low | 0.1% Low | Min / Max FPS | Median ms | P99 ms | Longest Frame |
|---|---|---|---|---|---|---|---|---|---|
| `2026-12-15 05:00:07` | 1st run (world load) | `60.2 s` / `2,398` | **`39.87`** | `19.30` | `12.60` | `10.09` / `265.73` | `24.981 ms` | `40.434 ms` | — |
| `2026-12-15 05:01:13` | 2nd run (warm) | `56.6 s` / `2,132` | **`37.65`** | `24.23` | `20.37` | `18.74` / `76.09` | `26.411 ms` | `38.929 ms` | `53.36 ms` (@ `30.21 s`) |
| `2026-12-15 05:02:18` | 3rd run (warm) | `56.6 s` / `2,112` | **`37.31`** | **`24.67`** | **`21.56`** | `19.77` / `75.28` | `26.613 ms` | `38.253 ms` | `50.59 ms` (@ `28.30 s`) |
| **Launcher 3-Run Avg** | — | `3` runs | **`38.3`** | **`22.7`** | **`18.2`** | — | — | — | — |

* **Run 4B (`LARP_KEEP_SRV_LAYOUT=1`) Verdict:**
  * **Avg FPS:** Flat (`38.3` avg; `37.31–37.65` warm vs `37.37–37.75` without flag — within noise). Preserving `LAYOUT_SHADER_RESOURCE` (`DCC/HTILE` hints on RDNA 2) did not unlock higher average GPU throughput in this workload.
  * **Frametime Stability & Lows:** Clean `exit 0`, `0` dropped draws, `0.0 ms` pipeline waits during Runs 2–3, `no_room = 0`, `refused = 0` (`card_mb = 9,677 MB < 10,206 MB` target, `PC memory = 1.0 GB`). Warm `1%` (`24.23–24.67` vs `23.39–23.65`) and `0.1%` (`20.37–21.56` vs `18.33–20.83`) lows plus worst warm frame spikes (`50.59–53.36 ms` vs `55.50–58.47 ms`) were slightly cleaner than Run 4A.

  * **Reminder (`LARP_KEEP_SRV_LAYOUT=1`):** Kept enabled in `launcher.ini` (`advanced`) for now due to steadier frametime lows; **remove `; LARP_KEEP_SRV_LAYOUT=1` from `launcher.ini` if any visual glitch (stale/missing aliased textures or artifacts) appears or when reverting to default safety** (earlier-list `texture::alias` copies are skipped while active).

---

## Pending Changes for Next Runs
- [x] Set Windows virtual memory / page file to **System managed**
- [x] Keep RAM at `5200 MT/s` (BIOS won't boot at `5600 MT/s`)
- [x] **Run 2 (`release` `larp.exe`, NO `diagnostics`):** Tested `wave_lanes = 32` (`37.03 / 37.13 fps` warm, jagged tile blocks — **reverted**)
- [x] **Revert `wave_lanes` back to `default` (64 lanes)** in `options.ini`
- [x] **Run 3 (`diagnostics` `larp.exe` + `GPU_TIMING=1`):** Captured full Route 1 per-shader GPU timing breakdown on RX 6750 XT (`48426bae580a080c`, `3cf39f4495b908d0`, `e06a21f3cea46973`, `191ecaed66eea3b1`, `39f0e9aeb156a61c`, RT VBuffer passes)
- [x] **Restore normal release `larp.exe` & clean `launcher.ini`** (`x`, `hdr = on`, `advanced = NO_MODS=1; DISPLAY_SIZE=1920x1080`)
- [x] **Optimization Pass #1 implemented, fixed & benchmarked** (`crates/larp-shader/src/emit/bitcode/opt.rs` -> `E:\Archives\larp-amd-4.7.3 - Amit\bin\larp.exe`, stable `39.12 / 37.77 / 37.65 fps`)
- [x] **Optimization Pass #2 implemented, deployed & benchmarked (Run 4A & Run 4B)** (`larp.exe` `7EDD057F...`: `38.3` avg both default & `LARP_KEEP_SRV_LAYOUT=1`, Run 4B best warm lows `24.67` / `21.56`, `0` crashes, `no_room = 0`, `refused = 0`)
- [ ] **Pass #3 (High-Impact GPU Gains — Next):** Port `larpcity/larp #6874` (`constant-root-srv` / `root-srv-2-list-words`, `-6.31 ms/f` reported by upstream), `#6758` (`pager.rs` warm LIFO committed block pool), `#6796` (piece-wise upload arena & texevent recycling), `#6803` (`1080p` native line scaling), and deep optimization of `3cf39f4495b908d0` (`%301` 10x `NonUniform` handle) + `48426bae580a080c` (`CSGenerateHairIB`)!
