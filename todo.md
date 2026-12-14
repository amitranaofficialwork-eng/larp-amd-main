3. The consolidated RX 6750 XT optimisation worklist
This is the useful part. I've merged overlapping reports into distinct engineering tasks. The list is ordered by potential impact, not by how easy each task is.

Priority: P0 = investigate first · P1 = high-value optimisation · P2 = secondary · P3 = experimental
A. Shader compiler and GPU execution
P0 · Highest potential
1. Reduce VGPR pressure in translated compute shaders
- Target 39f0e9aeb156a61c first.
- Investigate the 256 VGPR allocation and 2,624-byte scratch spill.
- Examine SGPR pressure, wide control-flow merges and phi-node copies.
- Test alternate CFG lowering strategies.
- Measure VGPRs, SGPRs, scratch usage and ISA instruction count.
2. Optimise repeated descriptor heap lookups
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
5. RDNA 2 wave-width optimisation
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
15. Improve FSR 3.1 frame-generation pacing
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
