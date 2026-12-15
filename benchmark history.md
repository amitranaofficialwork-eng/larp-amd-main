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

  * **Reminder (`LARP_KEEP_SRV_LAYOUT=1`):** Kept during Run 4B for steadier lows; **removed from `launcher.ini` prior to Pass #3** (note `vodka-rdna #128`: `LARP_KEEP_SRV_LAYOUT=1` also silently disables open-world FSR 2× Frame Generation).

---

## Optimization Pass #3 — 2026-12-15 (`larpcity #6874` Constant Root SRVs + `#6803` Native 1080p Lines)
**Deployed binary:** `E:\Archives\larp-amd-4.7.3 - Amit\bin\larp.exe` (`SHA-256: 4A906261CC6C7A6FA100044314AA90F2CDD9430D33243F6C95965AB962B0AE35`)
**Source changes:** `larp-shader` ([lib.rs](file:///c:/Users/amitk/Downloads/larp-amd-main/crates/larp-shader/src/lib.rs), [shader.rs](file:///c:/Users/amitk/Downloads/larp-amd-main/crates/larp-shader/src/emit/shader.rs), [mod.rs](file:///c:/Users/amitk/Downloads/larp-amd-main/crates/larp-shader/src/emit/mod.rs), [lower.rs](file:///c:/Users/amitk/Downloads/larp-amd-main/crates/larp-shader/src/emit/lower.rs), [opt.rs](file:///c:/Users/amitk/Downloads/larp-amd-main/crates/larp-shader/src/emit/bitcode/opt.rs)), `larp-gpu` ([shader_cache.rs](file:///c:/Users/amitk/Downloads/larp-amd-main/crates/larp-gpu/src/shader_cache.rs) `Version=3`, [pipeline/host.rs](file:///c:/Users/amitk/Downloads/larp-amd-main/crates/larp-gpu/src/pipeline/host.rs), [draw.rs](file:///c:/Users/amitk/Downloads/larp-amd-main/crates/larp-gpu/src/draw.rs), [shadow.rs](file:///c:/Users/amitk/Downloads/larp-amd-main/crates/larp-gpu/src/shadow.rs), [host.rs](file:///c:/Users/amitk/Downloads/larp-amd-main/crates/larp-gpu/src/host.rs), [dlss.rs](file:///c:/Users/amitk/Downloads/larp-amd-main/crates/larp-gpu/src/dlss.rs)), `larp-hle` ([settings/look.rs](file:///c:/Users/amitk/Downloads/larp-amd-main/crates/larp-hle/src/settings/look.rs)).

### Run 5A (`LARP_CONSTANT_ROOT_SRV=1` default ON, `LARP_KEEP_SRV_LAYOUT` removed, `2026-12-15 06:15–06:17 UTC`)
> Config: `launcher.ini` = `x` / `hdr = on` / `advanced = NO_MODS=1; DISPLAY_SIZE=1920x1080` (`LARP_KEEP_SRV_LAYOUT` removed). First launch after `shader_cache` `Version=3` bump translated **`24,093` shaders** and built **`80,452` pipelines** (`05:53–06:14 UTC`) before starting Route 1.

| Run (`UTC`) | Warmth | Duration / Frames | Avg FPS | 1% Low | 0.1% Low | Min / Max FPS | Median ms | P99 ms | Longest Frame |
|---|---|---|---|---|---|---|---|---|---|
| `2026-12-15 06:15:11` | 1st run (post-compile entry) | `60.2 s` / `2,423` | **`40.23`** | `21.12` | `12.28` | `8.27` / `91.14` | **`24.829 ms`** | **`38.033 ms`** | `120.85 ms` (@ `11.25 s`) |
| `2026-12-15 06:16:16` | 2nd run (warm) | `56.6 s` / `2,099` | **`37.06`** | `23.42` | `20.71` | `20.31` / `74.96` | `26.629 ms` | `39.646 ms` | **`49.25 ms`** (@ `7.34 s`) |
| `2026-12-15 06:17:21` | 3rd run (warm) | `56.6 s` / `2,075` | **`36.65`** | `23.64` | `20.42` | `19.14` / `118.00` | `27.062 ms` | `39.759 ms` | `52.26 ms` (@ `42.68 s`) |
| **Launcher 3-Run Avg** | — | `3` runs | **`38.0`** | `22.7` | `17.8` | — | — | — | — |

### Telemetry & Verdict (`play.log`): **STABLE (`exit 0`, `refused = 0`), What Happened vs Pass #2**
1. **Stability & VRAM:** Clean `exit 0`, **`0` dropped draws**, `no_room = 0`, `refused = 0`, `level = 0`, peak `card_mb = 9,416 MB` (`budget_mb = 10,105 MB`, `target_mb = 9,789 MB`), `PC memory = 1.1–1.2 GB`. All `87` shader replacements kept (`0` refused).
2. **Why Warm Runs Were `37.06 / 36.65` vs `37.37 / 37.75` (Pass #2 Run 4A):**
   * **System RAM clocked down to `4800 MT/s` (`-7.7%` vs `5200 MT/s`):** `play.log` (`05:53:15`) logged `[advisor] Desktop RAM is running at 4800 MT/s` (all prior runs ran at `5200 MT/s`).
   * **Post-20-min full shader/PSO compile commit pressure:** Compiling all `24,093` shaders (`1.00 GB` translations) and `80,448` pipelines in the same process left only **`0.7–1.7 GB` free physical RAM** (`commit 44.6/45.4` -> `45.6/46.4 GB`), alongside minor pipeline waits in Runs 2–3 (`36.8 ms / 4 waits` and `18.8 + 9.8 ms / 3 waits`) and `81%–96%` GPU occupancy (`5.2–6.4 ms` CPU preparing vs `93%–97%` in Pass #2 Run 4A).
   * **`LARP_CONSTANT_ROOT_SRV=1` alone is flat on RDNA 2:** Constant view-heap descriptor promotion (`t128+`) helps NVIDIA heap stalls most; RDNA 2's main GPU cost sits in fixed list words (`t252`, tested next via `LARP_ROOT_SRV=2`), dynamic `NonUniform` loops (`3cf39f4495b908d0`/`e06a21f3cea46973`), `48426bae580a080c`, `title barriers` (`4.12–5.65 ms/f`), `191ecaed66eea3b1`, and `a53a7977fe762268` (`v_mul_legacy_f32`). (Note: `#6803` only alters native `scale >= 1.0` frames, not internal `~720p` TAAU frames.)
   * **Highlight:** Run 1 (`40.23 fps`, `24.829 ms` median, `38.033 ms` P99) was the fastest Run 1 recorded so far, and Run 2's longest single-frame spike (`49.25 ms`) was clean.

---

### Run 5B — `LARP_ROOT_SRV=2` (Route 1, 2026-12-15 06:31–06:34 UTC)

**Prefer the 5A default for now.** Across rides 2 and 3, 5B averaged **35.90 FPS** against **36.86 FPS** for 5A (−2.6%). Both warm rides were slower than either 5A warm ride. The first ride's two long stalls explain the much larger drop in launcher lows.

The deployed `larp.exe` SHA-256 matches Pass #3 above. `logs/launch.log` confirms `LARP_ROOT_SRV=2` (fixed list words as root constants). This was the only settings difference across the six 5A/5B snapshots in `data/benchmark/settings`. Both sessions used Series X, 1920×1080 TAAU, HDR, Wave64, FG off, default constant root SRVs and no `LARP_KEEP_SRV_LAYOUT`. Both reported RAM at `4800 MT/s`.

| Run (UTC) | Warmth | Duration / Frames | Avg FPS | 1% Low | 0.1% Low | Min / Max FPS | Median ms | P99 ms | Longest Frame |
|---|---|---|---|---|---|---|---|---|---|
| `2026-12-15 06:31:57` | 1st (camera mismatch) | 61.6 s / 2,326 | **37.76** | 9.07 | 1.82 | 1.24 / 101.20 | 25.778 | 41.288 | 803.59 ms @ 12.13 s |
| `2026-12-15 06:33:02` | 2nd (warm) | 56.6 s / 2,036 | **35.97** | 23.29 | 20.07 | 18.58 / 95.16 | 27.562 | 39.804 | 53.81 ms @ 13.53 s |
| `2026-12-15 06:34:08` | 3rd (warm) | 56.6 s / 2,028 | **35.83** | 22.79 | 20.22 | 19.01 / 193.23 | 27.738 | 41.229 | 52.62 ms @ 15.39 s |
| **Launcher 3-run avg** | — | 3 runs | **36.5** | **18.4** | **14.0** | — | — | — | — |

#### What changed on the warm rides

Arithmetic means of rides 2 and 3 from `data/benchmark/results.csv`. Frame-time columns average each ride's reported statistic. Deltas use the unrounded means.

| Metric | 5A default | 5B mode 2 | Change |
|---|---:|---:|---:|
| Average FPS | 36.855 | 35.900 | −0.955 |
| 1% low FPS | 23.53 | 23.04 | −0.49 |
| 0.1% low FPS | 20.565 | 20.145 | −0.420 |
| Median frame (ms) | 26.8455 | 27.6500 | +0.8045 |
| P99 frame (ms) | 39.7025 | 40.5165 | +0.8140 |

**The biggest loss was in seconds 24–44.** Averaging the two warm curves per setting in `data/benchmark/curves`, 5B trailed 5A in all 21 of those seconds (34.81 vs 37.07 FPS). That stretch accounts for 95 of the 107 fewer frames across both rides' 56 complete seconds. The full rides include a partial final second and lost 110 frames combined.

#### What the logs show

* **First ride.** `camera_off_most` reached 3,915.67 versus 0 on both warm rides. The curve recorded 803.6 and 748.3 ms frames in measured seconds 4 and 8. Those two frames alone account for about 94% of the time in the three slowest frames used for the 0.1% low. The table uses `play.log` time since route start, while the curves count measured frame time.
* **Stall evidence.** At 06:31:00 and 06:31:04 UTC, `play.log` reported that the GPU had no work for 782 and 725 ms respectively. The corresponding windows recorded zero pipeline waits. The cause of the gaps is unresolved. Keep ride 1 in the launcher average and exclude it from the warm comparison.
* **Warm rides.** Host samples ending during the rides showed 4.5–6.9 ms/frame preparing 6,243–9,672 draws/frame, work queued 82–98% of the time and zero reported drops per frame. Ride 2 had no pipeline waits. Ride 3 logged two waits totaling 41.3 ms across threads at 06:33:29 UTC, before the slower stretch. Neither ride logged pipeline waits during seconds 24–44.
* **Memory and exit.** Peak sampled card use was 9,649 MB against a 9,983 MB target and 10,305 MB budget. All ride summaries showed `no_room=0`, `refused=0` and `level=0`. Warm samples showed 5.5 GB free RAM but only 0.5–0.6 GB of system commit headroom (39.8–39.9 of 40.4 GB). The launcher recorded `exit 0`.

**Next test.** Repeat 5A with `LARP_ROOT_SRV` unset, then 5B with `2`, keeping the build, RAM speed and cache warm-up consistent. Compare rides 2–3 and profile seconds 24–44 if the gap repeats. One session per setting cannot isolate the flag from session variation or distinguish CPU submission cost from GPU execution time.

---

## Optimization Pass #4 — 2026-12-15 (4A measured, 4B pending)

**Deployed 4A** to `E:\Archives\larp-amd-4.7.3 - Amit\bin\larp.exe`, SHA-256 `F567DB4140885A2D98881D0DC8A3BE7EF1B810AC5DB40432FFEFF75FFFD330D2`. Verified the previous Pass #3 binary at `bin\larp.pass3-4A906261.exe.bak` against its original hash.

* **4A** changes CPU command recording, descriptor waits, submission planning, RT build publication and streaming page release. The launcher still uses Run 5A settings. No shader, quality, ray budget or wave-width changes in this pass.
* **4B** is available in the same binary with `LARP_SCOPED_BARRIERS=1`. It scopes constant-buffer copies only. The general title barrier and hair dispatch costs remain open.
* **Tests** — 510 GPU, 213 shader and 272 HLE library tests passed (47 ignored). The diagnostics GPU suite also passed 510 tests. A separate hardware test copied three four-byte values correctly on both direct and compute queues on `1002:73df`, including reuse and the conservative source path. D3D12 SDK layer initialization returned `0x887A002D`, so debug-layer validation remains open.
* **Shader comparison** — `translate --validate --pipelines --list` on 20 selected containers produced byte-identical DXIL against Pass #3. All 5 pixel, 11 compute and 4 mesh pipelines were created, with 6 replacements accepted and 0 refused. The set included reflection shaders `41d9434155880e8a` and `be59cd593738e557`. The build retained the existing source-hash fallback for the shader manifest. In an isolated Wave64 cache, `prepare-shaders` with scoped barriers off translated 20/20, then on reused 20/20.

### Pass #4A — Route 1, 2026-12-15 08:14–08:16 UTC

**No measured warm FPS gain in this session.** Rides 2–3 averaged **36.41 FPS**, down 1.2% from Pass #3 Run 5A. All three saved settings matched 5A, including 1920×1080 TAAU output, frame generation off and `reflection_quality = title (low)`. Both sessions reported Wave64 and 4800 MT/s RAM. The launcher had no root-word, layout or scoped-barrier overrides.

| Finish (UTC) | Ride | Duration / frames | Avg FPS | 1% low | 0.1% low | Median ms | P99 ms | Longest frame (route time) |
|---|---|---|---:|---:|---:|---:|---:|---|
| 08:14:47 | 1, camera mismatch | 59.7 s / 2,358 | 39.47 | 19.10 | 13.19 | 26.057 | 41.402 | 98.21 ms @ 10.22 s |
| 08:15:53 | 2, warm | 56.6 s / 2,058 | 36.35 | 22.81 | 18.26 | 27.251 | 39.981 | 61.26 ms @ 34.26 s |
| 08:16:58 | 3, warm | 56.6 s / 2,065 | 36.47 | 23.93 | 21.91 | 27.365 | 39.706 | 46.85 ms @ 28.89 s |
| **Launcher** | All three | | **37.4** | **21.9** | **17.8** | — | — | — |

#### Warm comparison with Pass #3 Run 5A

Arithmetic means of rides 2–3 from `data/benchmark/results.csv`, including the means of the individual ride medians and P99s.

| Metric | 5A | Pass #4A | Change |
|---|---:|---:|---:|
| Average FPS | 36.855 | 36.410 | −0.445 |
| 1% low FPS | 23.53 | 23.37 | −0.16 |
| 0.1% low FPS | 20.565 | 20.085 | −0.480 |
| Median frame (ms) | 26.8455 | 27.3080 | +0.4625 |
| P99 frame (ms) | 39.7025 | 39.8435 | +0.1410 |

* **Where the gap opened.** In measured seconds 24–44 the two warm curves averaged 35.14 vs 37.07 FPS in 5A, losing 81 frames combined. Seconds 31–37 alone accounted for 43 of those frames. The other complete seconds recovered 31 frames. Including the partial final second, the two rides lost 51 frames overall. This middle stretch also slowed in 5B with different settings, so the cause remains open.
* **Frame pacing.** Ride 1 again showed a camera mismatch (`camera_off_most=3915.67`, zero on warm rides). Its reported 3,752.35 FPS maximum represents one unusually short interval. Ride 2's 61.26 ms hitch at 08:15:29 fell in measured second 33. The log recorded 23 ms with no GPU work and 21 ms of submission preparation summed across threads, including 14 ms sending textures. These timings can overlap. Ride 3's 21.91 FPS 0.1% low was the best single result in the CSV to date.
* **CPU and GPU.** All 22 host samples ending during warm rides reported zero pipeline waits and zero dropped draws or indirect executions per frame. Preparation took 4.3–7.7 ms/frame for 5,662–9,882 draws/frame, with GPU work queued 82–96% of the time. The median submission planning check was 0.073 ms/frame across 23 reports. No ordering violations or unsent dependencies were reported.
* **Memory and stability.** Peak sampled card use was 9,213 MB against a 9,458 MB target and 9,763 MB budget. Four texture compaction moves lacked space on ride 1 (`no_room=4`), with no further increase. Both `refused` and pressure `level` stayed zero during the rides. Warm system commit was 40.8–40.9 of 42.4 GB, with 4.4–5.2 GB physical RAM free. All 87 replacements loaded and the launcher reported `exit 0`.
* **Next measurement.** Prioritize texture uploads and submission timing in seconds 31–37. The first-use message from [constant_copy::enabled](crates/larp-gpu/src/host/constant_copy.rs) was absent from `play.log`. Confirm that the copy path actually runs before attributing any 4B result to it. The benchmark does not establish visual parity or resolve reflection grain.

---

## Pass #4A.1 — Route 1 profiling build deployed 2026-12-15

**Route 1 completed at 35.24 FPS warm.** The profiling build adds counters and a CSV. Its overhead and in-game visual parity remain unmeasured.

* Installed `bin\larp.exe` SHA-256 `51879D39B0F76EB3BAA463B5873F63C9E7DA63A7323DFBD29334521C6C4BCBEF`. Verified rollback file `bin\larp.pass4A-F567DB41.exe.bak`. Launcher settings are unchanged, including `NO_MODS=1; DISPLAY_SIZE=1920x1080`. Leave scoped barriers off for the first run.
* Run Route 1 three times in one session. Compare rides 2 and 3 with the same settings and memory conditions. Match each `data\benchmark\profiles\<UTC>.csv` to its curve and settings by timestamp. The profile retains the partial last second. In `logs\play.log`, look for `ride profile: recorded commands` and `ride profile: measured seconds 31-37`. Set `LARP_BENCH_PROFILE=0` for a later overhead check.
* Compare seconds 31–37 against 24–30 and 38–44. Check the worst frames alongside queue idle time, submission lock, blocked time, list preparation, mip copies, event reads, upload drain and slot maintenance. `UnreadUs` is part of `EventTakeUs`. Time can overlap across threads and workers can cross present boundaries. Check `HostFrames` before attributing a spike to one present. These counters cannot measure GPU barrier time.
* A zero `copies` count rules out a scoped-copy A/B on this ride. With copies present, `eligible_sources` counts private sources even when disabled. With the flag on, check `scoped_sources` and `fallback_sources` separately. Fallback sources retain global UAV ordering. Keep the same profiling build for both sides.
* The title buffer path translates buffer entries into globals and loses resource identity. Widening and access fallback precede final recording. `FullGlobals` excludes separate `SyncWaits`. The hair compute shader `48426bae580a080c` has 64 threads per group, six raw load sites and a UAV store. Direct and indirect counts measure recording attempts. Trace the written buffer through its next consumer before narrowing any synchronization.

### Offline checks

* 4A and 4A.1 emitted identical DXIL for 20 selected shaders, including both reflection targets. Each build validated and created all 20 pipelines. Six replacements were accepted, zero refused. The profiling and scoped configurations each reused all 20 shader cache entries prepared by 4A in an isolated cache.
* In a separate test build, ran the [shader candidates](crates/larp-shader/experiments/rdna2.rs) after module cleanup, followed by dead-code elimination, on the 20 raw translations with AMD RDNA 2 and Wave64 selected. All validated and the four changed shaders created pipelines. The conservative legacy multiply pass removed 19 guards total. `a53a7977fe762268` lost 12 guards (294,340 → 293,768 bytes). The other changes were `19acd330dacc8f32` (5), `43fc2af1f70920f1` (1) and reflection shader `be59cd593738e557` (1). The discard pass found no removable calls or output arms. These experiments stay test-only pending evidence of a GPU benefit and matched visual captures.

---

### Pass #4A.1 — Route 1, 2026-12-15 08:50–08:52 UTC

The launcher reported **36.4 / 20.8 / 15.0 FPS** across three rides. Ride 1 again had a camera mismatch (`camera_off_most=3915.64`, zero on rides 2–3). Use rides 2–3 for comparisons. All 6,321 profile rows matched the saved frame counts, each had one host frame and each complete second matched its launcher curve.

| Finish UTC | Ride | Duration / frames | Avg FPS | 1% low | 0.1% low | Median ms | P99 ms | Longest frame / measured second |
|---|---|---|---:|---:|---:|---:|---:|---|
| 08:50:34 | 1 | 60.2 s / 2,331 | 38.70 | 20.22 | 12.51 | 25.835 | 41.035 | 95.88 ms / 4 |
| 08:51:39 | 2 | 56.6 s / 2,009 | 35.48 | 21.19 | 16.34 | 27.942 | 41.473 | 67.18 ms / 16 |
| 08:52:45 | 3 | 56.6 s / 1,981 | 35.00 | 20.95 | 16.19 | 28.214 | 42.960 | 66.50 ms / 29 |

| Warm ride means | 4A | 4A.1 | Change |
|---|---:|---:|---:|
| Average FPS | 36.41 | 35.24 | −3.21% |
| 1% low FPS | 23.37 | 21.07 | −9.84% |
| 0.1% low FPS | 20.085 | 16.265 | −19.02% |
| Median frame (ms) | 27.308 | 28.078 | +0.770 |
| P99 frame (ms) | 39.8435 | 42.2165 | +2.373 |

The saved graphics settings matched 4A. The only switch difference was explicit `LARP_BENCH_ROUTE=1` versus `all` in 4A, which also ran Route 1. Wave64, 4800 MT/s RAM, 1080p TAAU output, frame generation off and title-low reflections were unchanged. One session per build cannot separate profiler overhead from session variability.

#### Warm profile analysis

Counts combine both rides. FPS uses complete seconds. Timings are frame-weighted means in ms per present. CPU stage times can overlap and the mip stage sits inside texture work.

| Measured seconds | 4A FPS | 4A.1 FPS | Frame delta | Frames ≥50 ms | Queue idle | Prep | Textures | Mip send | Small buffers |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 24–30 | 33.86 | 33.21 | −9 | 6 | 4.65 | 6.71 | 2.59 | 1.09 | 3.00 |
| 31–37 | 34.14 | 33.21 | −13 | 0 | 3.86 | 6.94 | 2.61 | 1.15 | 3.07 |
| 38–44 | 37.43 | 35.57 | −26 | 1 | 3.08 | 6.55 | 2.29 | 0.93 | 3.13 |

* **Average FPS and hitches have different patterns.** The warm pair lost 133 frames overall. Only 13 were lost in seconds 31–37. Seconds 1–23 and 45–56 lost 40 and 42 respectively. Six of nine warm frames ≥50 ms clustered in seconds 24–30.
* **Streaming bursts are the strongest lead for the lows.** Of 22 warm frames with at least 1,000 mip operations, 15 took ≥40 ms (68%) versus 71 of 3,968 others (1.8%). On ride 2 frame 967, second 28, 3,499 operations coincided with 24.55 ms in mip send, 31.73 ms in the texture stage, 33.84 ms queue idle and a 57.01 ms frame. Ride 3 frame 996 had 38.89 ms idle but only 7.69 ms in mip send. Other contributors remain open. The event-upload and unread counters stayed zero across all rides. Mip operations include uploads, copies and view updates.
* **Small-buffer work averaged 2.87 ms per warm frame**, versus 2.26 ms for the texture stage. Ride 3 frame 952, second 27, spent 19.28 ms in small-buffer work during a 51.02 ms frame. Split heap and owned-buffer sends before changing scheduling. Warm submit-lock and blocked times peaked at 22 and 65 microseconds per frame respectively.
* **One distinct pipeline hitch.** Ride 2 frame 575, second 16, contained all three warm pipeline waits. The longest was 37.8 ms, totaling 71.43 ms across threads, with 38.96 ms queue idle in a 67.18 ms frame. Ride 3 had zero waits.
* **Skip 4B on Route 1.** All rides recorded zero promoted constant copies, full globals and explicit sync waits. The warm pair still recorded 2,626,110 title batches, 410,468 widened entries and 1,917 direct hair dispatches, zero indirect. Four of nine ≥50 ms frames included a hair dispatch. These counts cannot establish GPU stall time or justify weaker ordering.
* **Health.** All 22 warm host reports showed zero dropped draws and indirect executions per frame. GPU work was queued 83–96% of the time. All 23 submission reports showed zero ordering violations and unsent dependencies. Warm sampled card use peaked at 9,150 MB against a 9,376 MB target and 9,678 MB budget. No allocation refusals, compaction space failures or pressure escalation appeared in those samples. Warm system commit reached 40.2 of 41.4 GB. The launcher reported exit 0.

**Control status.** A same-build 4A.1 profile-off control was not recorded. Pass #5 also changed submission and priority behavior. The effect of profiling alone remains unknown.

---

## Optimization Pass #5 — 2026-12-15, opt-in profiling, translator priority, copy batching and mip scratch reuse

**Deployed binary:** `E:\Archives\larp-amd-4.7.3 - Amit\bin\larp.exe` (`SHA-256: 5E966198081D3BC894E6639E8FDE69A7F5A1BF8D2324946B4F62164726012CED`; rollback backups preserved: `bin\larp.pass4A-F567DB41.exe.bak`, `bin\larp.pass3-4A906261.exe.bak`).

### Hypotheses from Pass #4A / #4A.1 profiles
1. **Profiler overhead.** 4A.1 recorded about 658 title batches per warm frame, with several atomic additions per batch. The 1.17 FPS warm gap to 4A is a session difference. Its cause remains unmeasured.
2. **Submission work.** Warm small-buffer stages averaged 2.85–2.89 ms/frame and included heap and tile work. The queue path does not establish ReBAR status. The hardware and code review below confirms large BAR support.
3. **Thread scheduling.** The six list translators normally run above normal, sharing CPU time with title workers. Demand mode tested a lower priority when no caller was waiting.
4. **Burst Texture Allocations & Refcount Churn (`MipSendUs = 24.55 ms` on `3,499` ops):** `mips_send` allocated/dropped scratch containers every call and cloned `ID3D12Resource` per op before deduplicating.

### Changes implemented in Pass #5
1. **Opt-in Benchmark Counters + Split `SmallSend` Metrics ([ride.rs](file:///c:/Users/amitk/Downloads/larp-amd-main/crates/larp-gpu/src/ride.rs), [bench.rs](file:///c:/Users/amitk/Downloads/larp-amd-main/crates/larp-hle/src/modules/gameinput/bench.rs), [host.rs](file:///c:/Users/amitk/Downloads/larp-amd-main/crates/larp-gpu/src/host.rs)):**
   - Made `ride::Profile` opt-in via `LARP_BENCH_PROFILE=1`.
   - Added `HeapSendUs` and `TilesSendUs` breakdown counters inside `ride::Profile` (only sampled when `LARP_BENCH_PROFILE=1`).
2. **Demand-Driven Translator Priority (`PriorityMode::Demand`, default) ([list/thin.rs](file:///c:/Users/amitk/Downloads/larp-amd-main/crates/larp-gpu/src/list/thin.rs)):**
   - Ported `VODKA v0.7.3 #2091` demand priority: `larp-list-*` threads run at `NORMAL (0)` while ahead of submissions, stepping up to `ABOVE_NORMAL (+1)` only while `Recording::wait()` has an active caller waiting (cached thread-local priority, zero syscall in steady state; `LARP_THIN_PRIORITY=above|normal|highest|demand` still supported).
3. **Per-Submission `copy_send` Coalescing ([host.rs](file:///c:/Users/amitk/Downloads/larp-amd-main/crates/larp-gpu/src/host.rs)):**
   - Coalesced adjacent `copy_send` calls (`pieces_send`, `small_send`, `heap_send`) within the same `Host::submit` (`PENDING_COPY`) into one open `ID3D12GraphicsCommandList`, flushing once on `signal_copies()` or any cross-queue `Wait` (`copies_behind_tiles`, `before_heap_copy`).
4. **Thread-Local `mips_send` Scratch & Push-Time Upload-Buffer Dedup ([host.rs](file:///c:/Users/amitk/Downloads/larp-amd-main/crates/larp-gpu/src/host.rs)):**
   - Reuses `MIPS_SCRATCH` and deduplicates upload-buffer references on insertion. Only selected vectors shrink when the resolved vector exceeds 4,096 entries. The cap does not apply to the entire scratch allocation.

### Offline Verification (Post-Final Edit)
- Unit tests (`1,001 passed; 0 failed`): `larp-gpu` **`512 passed; 0 failed; 31 ignored`**, `larp-hle` **`273 passed; 0 failed; 5 ignored`**, `larp-shader` **`216 passed; 0 failed; 11 ignored`**.
- `larp.exe translate --validate --pipelines`: **`17 / 17`** shaders + D3D12 PSOs built on `RX 6750 XT` (`0` refused replacements).

---

## Pass #5B — Route 1, 2026-12-15 09:56–09:58 UTC

The installed executable matches the recorded 5B SHA-256 `E6B28CAD0FCED06765FEA1359776F884BCA7B7B008999C2528A29241DB0D4160`. It retains the Pass #5 copy batching and mip scratch changes and restores `PriorityMode::Above`. The saved settings and switches match 4A and Pass #5. All used the launcher's `all` selector with the single Route 1 ride. Neither scatter nor profiling was requested. No 5B profile CSV exists. The current `play.log` covers a later session (10:37–12:02 UTC), so it cannot attribute the 09:57 hitch.

| Finish UTC | Frames | Avg FPS | 1% low | 0.1% low | Median ms | P99 ms | Longest complete-second frame |
|---|---:|---:|---:|---:|---:|---:|---|
| 09:56:00 | 2,348 | 39.02 | 19.98 | 13.30 | 25.524 | 41.350 | 103.7 ms in second 4 |
| 09:57:05 | 2,000 | 35.33 | 20.77 | 13.53 | 28.053 | 42.294 | 94.5 ms in second 49 |
| 09:58:12 | 2,020 | 35.68 | 22.17 | 20.70 | 27.867 | 42.779 | 49.4 ms in second 42 |
| Launcher, all three | | **36.7** | **21.0** | **15.8** | | | |

| Warm means, rides 2–3 | Avg FPS | 1% low | 0.1% low | P99 ms | Complete seconds containing ≥50 ms frames |
|---|---:|---:|---:|---:|---:|
| 4A | 36.410 | 23.37 | 20.085 | 39.8435 | 1 / 112 |
| 5 | 35.890 | 18.19 | 15.755 | 50.3585 | 38 / 112 |
| 5B | 35.505 | 21.47 | 17.115 | 42.5365 | 3 / 112 |

**Frame pacing partially recovered.** Versus Pass #5 the warm 1% low rose 18.0%, P99 fell 15.5% and mean FPS fell 1.1%. 4A still leads 5B on all four warm metrics. In seconds 45–56, 5B delivered 860 frames over the two rides versus 924 for 4A, a loss of 64 of the 103 frames lost across both full rides. The comparison does not isolate copy batching, priority or profiler overhead.

### RX 6750 XT ReBAR and heap review

* Windows Configuration Manager returned a **16 GiB** `ResType_MemLarge` allocation for PCI `1002:73DF` at `0xF800000000–0xFBFFFFFFFF`. The separate 256 MiB range shown by the ordinary resource query is only one of its allocations. A direct [D3D12 OPTIONS16 query](https://microsoft.github.io/DirectX-Specs/d3d/D3D12GPUUploadHeaps.html) on this adapter returned `GPUUploadHeapSupported=true`. Creating and mapping a 64 KiB GPU upload UAV succeeded. The later log also shows `LARP_ZEROED_HEAPS` on, gated by the same feature in [heaps.rs](crates/larp-gpu/src/heaps.rs). No BIOS change is indicated.
* **Direct writes are disconnected in this tree.** [Shadow::fed_copy](crates/larp-gpu/src/shadow.rs) can save the CPU pointer, but the `fed_mapped()` accessor has no callers. [heapfeed::fill](crates/larp-gpu/src/heapfeed.rs) calls `fed_mapping()`, which always returns `None`. The copy-queue message is unconditional after initial fill. The `LARP_FED_GPU_UPLOAD` log reflects a requested allocation policy. Neither line measures direct writes. This disconnect and the scatter shader predate Pass #5 (present at `ff0c65c`).
* **Scatter is independent of ReBAR.** [Host::heap_scatter_send](crates/larp-gpu/src/host.rs) accepts batches with at least 64 heap copies to one destination, valid 4-byte alignment and 32-bit ranges. It resolves overlaps, groups by source and dispatches compute on the graphics queue. Unsuitable batches fall back to normal copies. The new pending-copy code flushes before a copy-queue wait on prior scatter. The ready log only proves shader initialization. Both paths share heap copy counters.
* **Offline validation.** 512 GPU library tests passed, 31 ignored. An isolated D3D12 test used the project's copy planner, root signature helpers and scatter HLSL with two source buffers, 2,001 overlapping writes and 928 disjoint ranges. Readback matched all 16,384 words. Mixed graphics/copy queue ordering, in-game performance and visual parity remain unverified.
* **Next test proposed after 5B.** Count eligible, dispatched and fallback batches plus bytes separately. Compare scatter off/on on one build with the same graphics and warm-up. In 5B, `LARP_HEAP_SCATTER` affected the warm pipeline manifest identity. The 5B `HeapSendUs` timer covered the late drain and fence work only, while the early drain remained in `SmallSendUs`.

---

## Pass #6 — 2026-12-15 — 6A through 6E measured

Release SHA-256 `32690A59EF76ABCBC7E4D466EF41E42FCDF6CAD39A24F1BC1DFA6D1ADBF47BD7`. Verified installed image and rollback files `bin\larp.pass5B-E6B28CAD.exe.bak` and `launcher.pass5B.ini.bak` in the Amit installation. The only launcher change for 6A is `BENCH_PROFILE=heap`. No game cache wipe or graphics changes.

* **Default path.** Skip empty copy signals, remove a redundant signal and reuse contiguous ranges of resolved mip operations. Preserve copy ordering and mip wave boundaries.
* **Direct writes.** Connect the CPU mapping only for explicit `LARP_HEAP_DIRECT=1` on a mapped GPU upload heap. Keep initial fill queued. Serialize feed access in this mode and require an idle submission and clear stripe tracking. Busy or pending writes use staging. The extra serialization may offset savings.
* **Scatter.** Exclude the runtime toggle from warm manifest identity. Count eligible batches with scatter off. With it enabled, compare actual dispatches and bytes with copy bytes and small, invalid or unavailable batches.
* **Timing.** Read per-ride summaries in `logs\play.log` and frame CSVs in `data\benchmark\profiles`. Separate early and late heap drains, copy flush/fence, tile work and mip preparation, resolution, recording and publication. These CPU times can overlap or fall within larger stages. Avoid summing them as GPU time. Unrecorded full-profile columns in heap mode can show zero.
* **Offline checks.** 1,004 tests passed across GPU, HLE and shader libraries, 47 ignored. All 20 sampled shaders matched 5B DXIL byte for byte. All 20 validated and created pipelines, with six replacements accepted and zero refused. After seeding a separate test cache, direct alone and scatter alone each reused 20/20 shader entries. An isolated RX 6750 XT mixed-queue test combined initial copy, overlapping scatter, fallback copies and an idle mapped write. All 16,384 readback words matched. Live ordering, image quality and FPS still need in-game testing.

### 6A control — Route 1, 12:42–12:44 UTC

The screenshot, results CSV, curves and all 6,142 profile rows agree on the three runs. The log confirms one route, mapped GPU upload memory, direct writes disabled and zero scatter dispatches. The saved settings match 5B except for heap profiling. Local snapshot under `target/pass6a-20261215-124445/` includes the log, launcher, results, curves, settings and profiles.

| Finish UTC | Frames | Avg FPS | 1% low | 0.1% low | Median ms | P99 ms | Worst frame | Eligible / batches |
|---|---:|---:|---:|---:|---:|---:|---|---:|
| 12:42:32 | 2,104 | 37.17 | 23.96 | 21.84 | 26.814 | 39.408 | 48.9 ms at 28 s | 2,409 / 32,353 |
| 12:43:38 | 2,027 | 35.80 | 22.72 | 20.34 | 27.718 | 41.100 | 51.0 ms at 29 s | 2,634 / 31,043 |
| 12:44:45 | 2,011 | 35.52 | 21.73 | 18.07 | 28.005 | 41.864 | 57.3 ms at 27 s | 2,653 / 30,820 |
| Launcher, all three | | **36.2** | **22.8** | **20.1** | | | | |

| Warm means, rides 2–3 | Avg FPS | 1% low | 0.1% low | P99 ms | Complete seconds containing ≥50 ms frames |
|---|---:|---:|---:|---:|---:|
| 4A | 36.410 | 23.370 | 20.085 | 39.8435 | 1 / 112 |
| 5B | 35.505 | 21.470 | 17.115 | 42.5365 | 3 / 112 |
| 6A | 35.660 | 22.225 | 19.205 | 41.4820 | 4 / 112 |
| 6A vs 5B | +0.44% | +3.52% | +12.21% | −2.48% | +1 |

**Interpretation.** Warm lows and P99 improved over 5B. Average FPS was nearly flat. Four warm frames reached 50 ms, with a lower maximum than 5B's 94.5 ms. 4A still leads on all four means. Seconds 45–56 supplied 871 warm frames compared with 860 in 5B and 924 in 4A. Two warm rides, differing first-run durations and unknown profiling overhead limit attribution.

**Transfer coverage.** Across 4,038 warm frames, 5,287 of 61,863 batches qualified (8.55%), spread across 3,267 frames (80.9%). All 56,576 other batches were below 64 copies. Heap copies averaged 30.24 MiB/frame overall. Eligible byte share is unknown. CPU averages were 1.004 ms early heap, 0.510 ms late heap, 0.553 ms copy signal, 0.008 ms tiles and 0.720 ms mip send.

**Stutters.** The 36 warm frames ≥42 ms averaged 870 mip operations and 4.33 ms mip send, versus 128 operations and 0.72 ms overall. Ride 3 frame 942 (second 27, 57.346 ms) recorded 2,386 ops, 19.471 ms mip send including 10.578 ms resolution and 6.783 ms recording, plus an estimated 17.397 ms queue idle. Three of four ≥50 ms frames had at least 1,618 mip ops. The fourth (second 48) had just 0.804 ms mip send and 16.599 ms small send. Pipeline wait was zero throughout the warm profiles. Worker timings can overlap and land in adjacent intervals. Investigate bursts separately from scatter.

**Memory.** Sampled usage peaked at 9,466 MB against a 10,020 MB budget. The sparse compaction `no_room` counter reached 4 during ride 1 and stayed there. All summaries reported `refused=0` and `level=0`. No logged errors. Visual parity remains unverified.

### 6B scatter — Route 1, 12:53–12:55 UTC

Same build, heap profiling and graphics settings as 6A. Added only `HEAP_SCATTER=1`. Direct stayed off. The 6,207 profile rows and transfer totals matched the results and log. Snapshot under `target/pass6b-20261215-125509/`. Verified launcher backups for 6A and 6B.

| Finish UTC | Frames | Avg FPS | 1% low | 0.1% low | Median ms | P99 ms | Worst frame | Scattered batches | Dispatches |
|---|---:|---:|---:|---:|---:|---:|---|---:|---:|
| 12:53:00 | 2,102 | 37.11 | 23.54 | 20.07 | 26.819 | 39.363 | 55.78 ms at 12 s | 2,346 | 9,876 |
| 12:54:04 | 2,057 | 36.32 | 23.15 | 21.24 | 27.201 | 41.207 | 50.08 ms at 27 s | 2,644 | 10,767 |
| 12:55:09 | 2,048 | 36.17 | 22.92 | 20.91 | 27.440 | 41.586 | 50.91 ms at 26 s | 2,562 | 10,266 |
| Launcher, all three | | **36.5** | **23.2** | **20.7** | | | | | |

| Warm means, rides 2–3 | Avg FPS | 1% low | 0.1% low | P99 ms | Frames ≥50 ms |
|---|---:|---:|---:|---:|---:|
| 6A | 35.660 | 22.225 | 19.205 | 41.4820 | 4 / 4,038 |
| 6B | 36.245 | 23.035 | 21.075 | 41.3965 | 2 / 4,105 |
| 6B vs 6A | +1.64% | +3.64% | +9.74% | −0.21% | |

**Result.** Both warm rides improved on average and both lows versus the corresponding 6A ride. P99 barely changed. Seconds 45–56 accounted for 40 of the 67 additional frames (911 vs 871). Compared with 4A, 6B led on the 0.1% low, while 4A retained a small FPS and 1% low lead and a lower P99. Keep scatter as the leading Pass #6 candidate pending repetition without profiling and a visual check.

**Coverage.** All 5,206 eligible warm batches ran in 21,033 dispatches across 3,312 of 4,105 frames. The other 55,836 batches were small. Zero invalid or unavailable batches. Scatter handled 44.04 GB out of 129.48 GB of recorded heap transfers (34.01%). Ordinary heap copies fell from 30.24 to 19.85 MiB/frame. Estimated queue idle fell from 2.696 to 2.039 ms/frame, while CPU preparation barely moved (5.953 to 5.919 ms). Early and late heap CPU time combined rose from 1.513 to 1.590 ms. These overlapping estimates do not establish causation.

**Warm spikes.** Ride 2 frame 953 recorded 1,622 mip ops and 10.703 ms mip send. Ride 3 frame 936 had zero mip ops and 35.095 ms of pipeline wait. The log confirms one 35.1 ms wait in the unlimited category, which includes compute and one-time work. The exact pipeline is unknown. The only other warm frame with pipeline wait recorded 0.640 ms.

**Memory and parity.** Peak sampled usage was 9,472 MB against a 10,079 MB budget. Sparse compaction reached `no_room=1`, with `refused=0` and `level=0`. Both 6A and 6B logged a mirrored memory-window warning. No logged errors. The benchmark screenshot cannot verify visual parity.

### 6C direct — Route 1, 13:04–13:06 UTC

Same release, graphics settings and heap profiling as 6A and 6B. Only `HEAP_DIRECT=1` was enabled among the two experiments. The log confirms mapping, active direct writes and zero scatter dispatches. All 6,041 frame rows match the three ride counts. Per-ride transfer totals agree with the log. Snapshot under `target/pass6c-20261215-130646/`.

| Finish UTC | Frames | Avg FPS | 1% low | 0.1% low | Median ms | P99 ms | Worst frame | Direct writes | Direct GB |
|---|---:|---:|---:|---:|---:|---:|---|---:|---:|
| 13:04:35 | 2,019 | 35.67 | 25.14 | 21.81 | 27.930 | 37.654 | 46.01 ms at 32 s | 66,017 | 5.49 |
| 13:05:40 | 2,038 | 36.01 | 24.22 | 21.64 | 27.493 | 38.800 | 50.87 ms at 29 s | 69,318 | 5.49 |
| 13:06:46 | 1,984 | 35.05 | 23.44 | 21.02 | 28.424 | 40.267 | 49.85 ms at 27 s | 72,446 | 5.73 |
| Launcher, all three | | **35.6** | **24.3** | **21.5** | | | | | |

| Warm means, rides 2–3 | Avg FPS | 1% low | 0.1% low | P99 ms | Frames ≥42 ms | Frames ≥50 ms |
|---|---:|---:|---:|---:|---:|---:|
| 6A control | 35.660 | 22.225 | 19.205 | 41.4820 | 36 / 4,038 | 4 |
| 6B scatter | **36.245** | 23.035 | 21.075 | 41.3965 | 34 / 4,105 | 2 |
| 6C direct | 35.530 | **23.830** | **21.330** | **39.5335** | 14 / 4,022 | 1 |

**Trade-off.** Against 6A, direct changed average FPS by −0.36%, raised lows by 7.22% and 11.06%, and cut P99 by 4.70%. Against 6B, average FPS fell 1.97% while P99 fell 4.50%. Both 6C warm rides had a lower P99 than their 6B counterparts. The 0.96 FPS spread between 6C warm rides exceeds the mean FPS gap between 6B and 6C. Repeat before choosing defaults.

**Direct coverage.** Warm rides recorded 141,764 direct writes across 3,123 frames. Direct bytes were 11.21 GB, or 8.88% of the sum of direct and queued heap bytes (115.11 GB queued). The counters recorded 29,543,346 busy checks and 95,006 pending-stripe fallbacks. These count attempts, while the queued byte counter reflects the copy plan. The idle check limits coverage. Keep the ordering checks intact.

**Timing.** Early and late heap CPU time combined fell from 1.513 ms/frame in 6A to 0.534 ms in 6C. CPU preparation fell from 5.953 to 4.775 ms while estimated queue idle rose from 2.696 to 3.004 ms. Timings overlap. Direct mode also changes feed serialization. The data does not isolate its cost.

**Remaining stutters.** Eight of the 14 warm frames ≥42 ms fell in seconds 26–29. Ride 2 frame 1013 had 2,170 mip operations and 10.610 ms mip send. The 35.1 ms pipeline wait from 6B did not recur. Both measured warm waits fell in second 50 of ride 3 (3.082 and 0.753 ms). Sampled card usage peaked at 9,440 MB against a 10,069 MB budget. All memory summaries had `no_room=0`, `refused=0` and `level=0`. No errors logged. Visual parity remains unverified.

### 6D direct plus scatter — Route 1, 13:14–13:17 UTC

The only change from 6C was adding `HEAP_SCATTER=1`. Same release, graphics settings and heap profiling. All 6,200 frame rows and per-ride transfer totals matched the results and log. Snapshot under `target/pass6d-20261215-131711/`.

| Finish UTC | Seconds | Frames | Avg FPS | 1% low | 0.1% low | Median ms | P99 ms | Worst frame (profile second) |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| 13:14:58 | 60.2 | 2,261 | 37.53 | 21.23 | 13.57 | 26.747 | 39.864 | 90.36 ms at 4 s |
| 13:16:04 | 56.6 | 1,962 | 34.65 | 22.94 | 18.22 | 28.829 | 39.780 | 56.53 ms at 30 s |
| 13:17:11 | 56.6 | 1,977 | 34.90 | 23.85 | 21.97 | 28.494 | 39.401 | 45.77 ms at 31 s |
| Launcher, all three | | | **35.7** | **22.7** | **17.9** | | | |

**Comparability.** Ride 1 recorded a maximum camera discrepancy of 3,915.65 m and five frames ≥50 ms. [The benchmark](crates/larp-hle/src/modules/gameinput/bench.rs) compares the requested camera with the rendered position. The cause is unknown. Both warm rides recorded zero discrepancy, as did all 6A–6C rides. Use only rides 2–3 for the comparison.

| Warm means | Avg FPS | 1% low | 0.1% low | P99 ms | Frames ≥42 ms | Frames ≥50 ms |
|---|---:|---:|---:|---:|---:|---:|
| 6A control | 35.660 | 22.225 | 19.205 | 41.4820 | 36 / 4,038 | 4 |
| 6B scatter | **36.245** | 23.035 | 21.075 | 41.3965 | 34 / 4,105 | 2 |
| 6C direct | 35.530 | **23.830** | **21.330** | **39.5335** | 14 / 4,022 | 1 |
| 6D both | 34.775 | 23.395 | 20.095 | 39.5905 | 18 / 3,939 | 2 |

**Decision.** Combining the paths lost 4.06% warm FPS versus 6B and 2.13% versus 6C. P99 was within 0.06 ms of 6C, but both lows were lower. Prefer 6C for the next pacing test. 6B remains the throughput candidate. Two warm rides per configuration are insufficient to establish a repeatable winner.

**Work distribution.** Warm rides recorded 106,548 direct writes (9.46 GB), 29,062,852 busy checks and 84,737 pending-stripe fallbacks. All 5,638 eligible batches scattered in 10,405 dispatches (69.37 GB). Ordinary heap copies accounted for 44.91 GB. Both paths handled bytes in 2,711 frames. Scatter moved 16.80 MiB/frame versus 10.23 in 6B. CPU preparation averaged 5.007 ms and estimated queue idle 2.554 ms versus 4.775 and 3.004 ms in 6C. This distribution alone cannot identify the cause of the FPS drop.

**Stutters and memory.** Twelve of 18 warm frames ≥42 ms occurred in seconds 26–31. The two ≥50 ms frames in ride 2 had 2,068 and 1,179 mip operations, 10.666 and 8.730 ms mip send, and zero recorded pipeline wait. Ride 3's 14.641 ms pipeline wait fell in a 29.59 ms frame. Sampled usage peaked at 9,482 MB against a 10,053 MB budget. Sparse compaction reached `no_room=1` with `refused=0` and `level=0`. The mirrored memory-window warning appeared again. No errors logged. The screenshot cannot establish visual parity.

### 6E direct, profiling off — Route 1, 13:23–13:25 UTC

Verified the Pass #6 executable and matched all three saved settings against 6C with only `BENCH_PROFILE=heap` removed. The log confirms active direct writes. Scatter remained off. Archived the log, launcher, results, settings and curves in `target/pass6e-20261215-132516/`. No per-frame profiles were generated, as expected.

| Finish UTC | Seconds | Frames | Avg FPS | 1% low | 0.1% low | Median ms | P99 ms | Worst frame (curve second) |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| 13:23:06 | 60.1 | 2,319 | 38.60 | 20.77 | 13.67 | 25.944 | 39.403 | 76.59 ms at 4 s |
| 13:24:11 | 56.6 | 2,039 | 36.01 | 23.86 | 21.02 | 27.594 | 38.918 | 48.07 ms at 41 s |
| 13:25:16 | 56.6 | 2,011 | 35.53 | 23.42 | 20.56 | 28.069 | 39.393 | 50.15 ms at 28 s |
| Launcher, all three | | | **36.7** | **22.7** | **18.4** | | | |

**Camera check.** The first ride repeated 6D's anomaly. Maximum rendered camera discrepancy reached 3,915.68 m even though the ride started at zero. Both warm rides stayed at zero throughout. Use rides 2–3 for comparisons. The [benchmark](crates/larp-hle/src/modules/gameinput/bench.rs) advances the route on the game clock, times presents on the wall clock and skips the initial standstill. The log's elapsed ride time and the curve's measured seconds have different origins. The reason for the first-ride discrepancy remains open.

| Warm means | Avg FPS | 1% low | 0.1% low | P99 ms | Complete seconds with a ≥50 ms frame |
|---|---:|---:|---:|---:|---:|
| 6A control | 35.660 | 22.225 | 19.205 | 41.4820 | 4 / 112 |
| 6B scatter | **36.245** | 23.035 | 21.075 | 41.3965 | 2 / 112 |
| 6C direct | 35.530 | **23.830** | **21.330** | 39.5335 | 1 / 112 |
| 6D both | 34.775 | 23.395 | 20.095 | 39.5905 | 2 / 112 |
| 6E direct, profiling off | 35.770 | 23.640 | 20.790 | **39.1555** | 1 / 112 |

**Decision.** Keep 6E as the unprofiled pacing baseline. Versus 6C, warm FPS rose 0.24 and P99 fell 0.378 ms, while the lows fell 0.19 and 0.54 FPS. These small differences do not isolate profiling overhead. 6B retained a 0.475 FPS lead with profiling on, while 6E had a 2.241 ms lower P99. No matched unprofiled scatter test yet. Visual parity still requires gameplay evidence.

**Diagnostics.** All 45 pipeline wait summaries reported zero waits. Sampled card usage peaked at 9,416 MB against a 10,053 MB budget. All memory summaries had `no_room=0`, `refused=0` and `level=0`. No logged errors. The 50.15 ms frame cannot be attributed to a specific CPU stage without per-frame data.

### Pass #7 investigation — seconds 26–31

Across ten warm 6A–6E rides, 42 of the 60 one-second intervals in this window had a reported maximum ≥42 ms, compared with 52 of 500 elsewhere. Eight of the ten intervals reaching 50 ms were in this window. These are counts of complete seconds using rounded curve maxima, not individual frame counts.

In the eight profiled 6A–6D warm rides, 32 of 44 frames ≥42 ms in this window recorded at least 1,000 mip operations. Six of the seven frames ≥50 ms did so. The remaining one recorded the 6B pipeline wait. Compare resolution, command recording, submission and queue idle around these bursts before changing synchronization. CPU timings overlap and do not establish causation.

---

## Pending Changes for Next Runs
- [x] Set Windows virtual memory / page file to **System managed**
- [x] **ReBAR hardware check** — 16 GiB large BAR confirmed on the RX 6750 XT. GPU upload heap support and mapping verified. RAM speed is a separate variable.
- [x] **Run 2 (`release` `larp.exe`, NO `diagnostics`):** Tested `wave_lanes = 32` (`37.03 / 37.13 fps` warm, jagged tile blocks — **reverted**)
- [x] **Revert `wave_lanes` back to `default` (64 lanes)** in `options.ini`
- [x] **Run 3 (`diagnostics` `larp.exe` + `GPU_TIMING=1`):** Captured full Route 1 per-shader GPU timing breakdown on RX 6750 XT (`48426bae580a080c`, `3cf39f4495b908d0`, `e06a21f3cea46973`, `191ecaed66eea3b1`, `39f0e9aeb156a61c`, RT VBuffer passes)
- [x] **Restore normal release `larp.exe` & clean `launcher.ini`** (`x`, `hdr = on`, `advanced = NO_MODS=1; DISPLAY_SIZE=1920x1080`)
- [x] **Optimization Pass #1 implemented, fixed & benchmarked** (`crates/larp-shader/src/emit/bitcode/opt.rs` -> `E:\Archives\larp-amd-4.7.3 - Amit\bin\larp.exe`, stable `39.12 / 37.77 / 37.65 fps`)
- [x] **Optimization Pass #2 implemented, deployed & benchmarked (Run 4A & Run 4B)** (`larp.exe` `7EDD057F...`: `38.3` avg both default & `LARP_KEEP_SRV_LAYOUT=1`, Run 4B best warm lows `24.67` / `21.56`, `0` crashes, `no_room = 0`, `refused = 0`)
- [x] **Pass #3 Run 5A (`LARP_CONSTANT_ROOT_SRV=1`, `LARP_KEEP_SRV_LAYOUT` removed):** `40.23 / 37.06 / 36.65` (`38.0` avg, `22.7` / `17.8` lows, `exit 0`, `no_room = 0`, `refused = 0`; RAM detected at `4800 MT/s` + post-20-min full PSO compile commit pressure `45.6/46.4 GB`).
- [x] **Pass #3 Run 5B (`LARP_ROOT_SRV=2`)** completed at 35.90 FPS warm (−2.6% vs 5A), with a clean exit.
- [x] **Pass #4A** completed with 36.41 FPS warm, 23.37 / 20.085 FPS lows and a clean exit.
- [x] **Pass #4A.1** — 35.24 FPS warm with profiling enabled. Zero promoted constant copies across 6,321 frames.
- [x] **Pass #5** (`SHA-256: 5E966198081D3BC894E6639E8FDE69A7F5A1BF8D2324946B4F62164726012CED`) — `ride.rs` opt-in (`LARP_BENCH_PROFILE=1`), `copy_send` `PendingCopy` coalescing, `mips_send` `MIPS_SCRATCH` + upload-buffer dedup, and `PriorityMode::Demand` default:
  - **Route 1 (3 runs, 2026-12-15 09:43–09:45 UTC):** Launcher summary `37.1` avg, `17.6` 1% low, `14.2` 0.1% low.
    - Run 1 (`09:43:05`, `60.2 s`, `2,371` f): `39.39` avg (`16.34` 1% low, `11.23` 0.1% low, min `9.26`, max `499.65`, med `24.961 ms`, P99 `53.154 ms`)
    - Run 2 (`09:44:10`, warm `56.6 s`, `2,021` f): `35.70` avg (`17.83` 1% low, `15.08` 0.1% low, min `14.01`, max `464.84`, med `27.881 ms`, P99 `51.003 ms`)
    - Run 3 (`09:45:15`, warm `56.6 s`, `2,042` f): `36.08` avg (`18.55` 1% low, `16.43` 0.1% low, min `16.02`, max `631.23`, med `27.495 ms`, P99 `49.714 ms`)
  - **Observation.** Warm average rose 0.65 FPS over 4A.1 with a tighter reported VRAM budget (9,547–9,628 MB, `no_room=521`, `level=1`, `moved=4,234`). The 1% low fell to 18.19 FPS. Priority was a candidate cause. No trace established translator starvation.
- [x] **Pass #5B** — 35.505 FPS warm, 21.47 / 17.115 FPS lows and 42.5365 ms P99. Above-normal scheduling restored. See the comparison and hardware review above and [todo.md](todo.md).
- [x] **Pass #6A** — 35.66 FPS warm, 22.225 / 19.205 FPS lows and 41.482 ms P99. Heap profiling captured 5,287 eligible batches across rides 2–3.
- [x] **Pass #6B** — scatter measured at 36.245 FPS warm, 23.035 / 21.075 FPS lows and 41.3965 ms P99.
- [x] **Pass #6C** — direct measured at 35.53 FPS warm, 23.83 / 21.33 FPS lows and 39.5335 ms P99.
- [x] **Pass #6D** — direct plus scatter measured at 34.775 FPS warm, 23.395 / 20.095 FPS lows and 39.5905 ms P99.
- [x] **Pass #6E** — warm 35.77 FPS, 23.64 / 20.79 FPS lows, P99 39.1555 ms. Retained direct only, profiling off.
- [ ] **Visual verification** — inspect moving reflections, glass, rain and wet surfaces against the reference.
