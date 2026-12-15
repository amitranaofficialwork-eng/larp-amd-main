# RX 6750 XT Optimisation Worklist & Pass #4

> **Hardware Profile:** AMD Radeon RX 6750 XT (`1002:73df`, RDNA 2 `gfx1031`, 12 GB VRAM) · Ryzen 5 9600X · 32 GB DDR5 @ 5200 MT/s · Windows 11 26H2 · Xbox Series X `1.0.2.1` (`1920x1080` native TAAU)
> **Rule:** Strict **1:1 console visual parity** — no dropped effects, no shortened RT rays, no destructive upscaling.
> **Benchmark baseline** — Run 5A defaults, Wave64, Game Default TAAU, frame generation off. Leave `LARP_ROOT_SRV` and `LARP_KEEP_SRV_LAYOUT` unset. Run 5B lost 2.6% warm FPS. Keep the layout override off for FSR 2× FG (`vodka-rdna #128`). Runs 5A and 5B reported 4800 MT/s RAM.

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
- [ ] **P0 · Bounded Warm LIFO Pager Pool & Off-Lock Decommits (`pager.rs`, `larpcity #6758`) & Upload Arena Recycling (`#6796`):** Reduce VirtualFree/VirtualAlloc decommit lock contention and recycle fence-tracked upload arenas/texevents cleanly.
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
