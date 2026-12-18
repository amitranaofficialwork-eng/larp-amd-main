# RX 6750 XT gameplay and 4.7.4 review

15 December 2026 · Ryzen 5 9600X · 12 GB RX 6750 XT · 6E gameplay logs, 16:11–16:13 UTC

## Pass 7E implementation audit · 16 December 2026

The [7D crash and 7E validation](benchmark%20history.md) belong to the native X Clarity profile. Keep this separate from uncapped throughput tests and from the earlier first-use pipeline stall.

### What remains from 4.7.4

Checked the local [30-file upstream comparison](https://github.com/iceboerg00/larp-amd/compare/amd-4.7.3...amd-4.7.4) at `b6f894917840c34f46832ac6b3f46abc65f25790`. All 14 retired replacement files are absent. Comparing added source lines against the working tree, the differences found were in the three audio modules with the 7D scheduling changes. The mip-bias default, WindowCull ordering, ray-start clamp, retired replacement exclusions, shader fixes, controller changes and pipeline-wait logic remain. The launcher still uses full pipeline waits. Changing the shorter-wait path cannot by itself improve this full-wait session. VSync and the managed card budget are additional local changes.

On 12 threads the mixer can register for Pro Audio while the two Opus workers and the XMA pool keep their non-real-time fallback priority. The XMA count includes its decoder. R5 changed multiple controls together, and R8's two warm rides include pressure. Keep audio offload for driving and measure any scheduling change independently.

### VODKA review for this RX 6750 XT

The [v0.7.6 notes](https://github.com/skuza-oss/vodka/releases/tag/v0.7.6) report a 180 km/h run on an RTX 3070 and Ryzen 5 7600. The reported improvement belongs to that setup. [v0.7.5](https://github.com/skuza-oss/vodka/releases/tag/v0.7.5) mainly changed NVIDIA Frame Warp runtime installation.

| Decision | Reason and verification |
|---|---|
| Adopt in 7E | Two-way cache of held shadow pointers and wider texture-use cache. Both recording paths consult the same cache. Exact pointer comparisons and the owning map still decide lifetime. Collision and reset tests cover both ways. |
| Fix locally | `descriptor/stage.rs` already clears cached texture descriptors. A separate dynamic path in `descriptor/host.rs` gave slots back while leaving GPU descriptors intact. Scrub texture SRVs while still exclusively owned, before `draw::State` releases the list's resource holds. The test checks both ownership order and the released range. |
| Keep under observation | `texevents::Hosted::drop` already uses submission retirement, and the placed texture holds its allocator piece via `SetPrivateDataInterface`. Preserve those guarantees. Track source/destination names for compaction. A prior `inside freed` report on a [different GPU and buffer heap](https://github.com/skuza-oss/vodka/issues/1979) does not identify our texture. |
| Next CPU comparisons | For [fast-driving streaming stalls](https://github.com/skuza-oss/vodka/issues/1896), measure time waiting for a requested pipeline vs time waiting for reads. Review compiler priority handoff, urgent reads, and then bulk staging only where the active direct-upload path still queues writes. Avoid bundling CPU affinity, async logging and queue ordering into the stability comparison. |
| Next image-quality comparisons | Profile failed mip upgrades and preserve the last complete texture until a replacement is ready. 7E.1 adopted the [temporary level vector removal](https://github.com/skuza-oss/vodka/pull/2454) and stopped querying allocator statistics for the managed pager decision. Compare matched camera views of wet asphalt, car glass and distant signs with pressure logged. Keep the native 1080p profile and default shader indexing while diagnosing the fault. |

For a replay use the same save, route and camera, with no live graphics toggle. Record time in world, driver budget, pressure transitions, compaction totals, pipeline waits, and the fault address and resource names if it recurs. A capped ride provides frame pacing and stability evidence. Compare headroom with the uncapped reference profile separately.

## 7C profiling and play presets, 16 December

Use **X Clarity** first for native 1080p TAAU on the RX 6750 XT. If GPU-heavy scenes dip, **X Lighting** keeps the Series X profile and uses FSR Quality. **S Balanced** trades shadow quality and the ultra texture overrides for headroom while keeping high mirrors, full texture detail, medium reflections and water SSR. **S Streaming** changes only the draw list mode relative to S Balanced. Try it if roads, models or textures arrive late at speed. **S Detail** keeps the higher shadow and texture overrides. **S Resolution** uses a 1440p game image and Series S defaults for shadows and reflections.

The FSR presets use sharpening 0.4, a launcher slider step below the old 0.5 value. This is a starting point for checking shimmer in motion. Native TAAU does not use the FSR sharpening slider. The game image and the 3840×2160 output window have different dimensions. All play presets request HDR, VSync, a 30 FPS cap, no frame generation and a 10 GiB soft budget. A cap is not a minimum frame rate. The launcher updates picture settings, console selection, HDR, draw list mode and Advanced switches on Apply. The existing active settings stay untouched until then.

### Finding performance issues locally

1. Use **Reference** for FPS and **GPU Profile** for diagnosis. Leave fixed benchmark settings off. Record three Route 1 rides per launch, keep the same save, route, display and cache, and archive the logs before the next launch. Use the same profiling mode on both sides.
2. Compare the last session in each archive with `python tools/compare_rides.py BASELINE CANDIDATE`. Each path can be a launch directory or an archive containing play.log, results.csv, settings/ and optional profiles/. The tool checks routes, picture settings, frame counts, timestamps and camera offset. It skips ride 1 by default. Review the changed switches and verify the executable and console separately.
3. Examine frame times alongside queue gaps, submission prep and mip bursts. Only complete GPU windows are frame-weighted. A program missing from a top-40 report has unknown cost. The copy queue has no direct timestamps. Host snapshots are simple window means. Queue coverage measures time with work queued, not GPU utilization. Never add overlapping totals.
4. Test one change without profiling. Reject a gain in mean FPS if frame pacing collapses. Check moving wet reflections, night glass, rain, driving audio and full-speed streaming on the same save before accepting a gameplay fix. Track current card use after returning to the same place as well as the high-water mark.

### Upstream evidence

The [RX 6750 XT report #1378](https://github.com/iceboerg00/larp-amd/issues/1378) initially used another launcher that left deferred lists enabled. The author later reported good high-speed driving with the repository launcher and deferred lists off. That machine had eight logical processors. Our 9600X has twelve. Verify the setting in play.log and compare pacing before adopting it.

[PR #1340](https://github.com/iceboerg00/larp-amd/pull/1340) explicitly ports VODKA 0.7.1 streaming work. [PR #1265](https://github.com/iceboerg00/larp-amd/pull/1265) addresses refused loads. Neither R0 nor R1 logged refusals. These are leads for a pressure trace during the chase. Local [pager.rs](crates/larp-gpu/src/pager.rs) also credits Jaxe for adaptive budgets and LarpCity for prior work. Review each proposal against local code and a reproduction before porting it.

The [7C launcher patch](patches/amd-4.7.3-custom-launcher-7c.patch) applies on top of the custom 7B launcher. The installed launcher uses its own preset table. The files in presets/ mirror the picture settings for manual use. See [benchmark history](benchmark%20history.md) for measured results.

### Reproducing the local findings

Run these commands from the source checkout against the retained test logs. The comparison checks the game build, console and graphics adapter when present in the log. Verify the renderer executable separately. R0, R1, R2 and R3 share the 7B renderer. The tested 7C release is R4.

```powershell
$profiles = 'E:\Archives\larp-amd-4.7.3 - Amit\profiles-7c'
python tools/compare_rides.py "$profiles\A" "$profiles\B2"
python tools/compare_rides.py "$profiles\R0" "$profiles\R2"
python tools/compare_rides.py "$profiles\Native"
python tools/compare_rides.py "$profiles\R0" "$profiles\R4"
python tools/compare_rides.py target/pass7a-20261215-173848 "$profiles\R4"
```

R2 showed why a periodic summary alone is insufficient. It reported 530 refusals, while an adjacent pressure event reported 2,318. The pool was full below the card target. The new partial growth calculation handles a budget refusal with less than 32 MiB left after the upload reserve. It does not change the pressure rules for allocation failures. A repeat under pressure should log the type of refusal and the budget before and after each growth decision to establish how many actual retries were avoided.

## 7B deployment and gameplay check

7B integrates the release changes reviewed below. The [benchmark history](benchmark%20history.md) records the 7A control and 7B validation. The earlier observations and suggestions below describe the 6E session. Use this check first on 7B.

1. Reopen the custom launcher and apply **Series S · 1080p · High Shadows & Reflections**. All three play presets now include `VSYNC=1` and `CARD_BUDGET_MB=10240`. Benchmark Baseline has neither override. The 30 FPS cap and picture settings are unchanged.
2. Check a panning cutscene and the same chase. Continue driving through the area after the frame rate recovers. Record the time of dips, screen tears or visible detail loss. Verify `vsync_requested=true`, `tearing=false` and the requested budget in the log. A first launch after the shader changes can still build pipelines.
3. Compare `card_mb` over time to `budget_mb`, `system_budget_mb` and `target_mb`. The target is at most 9,920 MiB with these presets. Required allocations can temporarily exceed it. `peak_card_mb` is a running maximum and cannot fall. A rising peak alone does not establish a leak. Check whether current usage settles after returning to the same scene, alongside `kept_mb`, `pending_heap_release_mb`, pool sizes and pressure. Preserve the logs before starting another session.

The 7A pager had a background worker and a frame tick writing the same budget. The worker used its last value even after the frame tick raised the live budget. The tick could grow toward the arena size beyond the managed ceiling. 7B applies the managed ceiling and category updates under the pager lock, rechecks usage before shrinking, and keeps the pause loan separate. Only unused mips are affected by the new cache ceiling. Existing streaming pressure behavior still applies. There is no measured gameplay result yet.

## Pre-7B observations

## What the session shows

**Tearing.** The logged swap chain was 3840×2160 with tearing allowed. FSR reported 1280×720 maximum input and 1920×1080 output, so the swap-chain dimensions alone overstate shading resolution. The [ordinary FG-off path](crates/larp-gpu/src/host.rs#L15970) uses interval zero with presentation flags. The existing [VSync helper](crates/larp-gpu/src/host.rs#L15114) is unused there. Try `NO_TEARING=1` in Advanced after applying the gameplay preset. It removes the tearing flag but keeps interval zero, so neither synchronized presentation nor a particular compositor mode is guaranteed. If tearing persists, wire and test interval one with zero flags on the normal path, checking latency and pacing separately from frame generation. See [DXGI Present](https://learn.microsoft.com/en-us/windows/win32/api/dxgi/nf-dxgi-idxgiswapchain-present).

**Chase dips.** Most gameplay samples averaged about 30 FPS over five seconds. Brief dips can disappear in those averages. The 1,039 ms frame at 16:11:29 UTC coincided with the transition from very few draws to thousands. Streaming pressure appeared later around 16:11:35. A separate 101.2 ms pipeline wait at 16:12:34 was in the unlimited group. There is no marker tying either hitch to the chase. CPU stage timings overlap. Adding them would overstate the cost.

**VRAM.** Sampled card usage peaked at 7,647 MB against a reported 11,474 MB budget with an 11,115 MB target. This capture cannot confirm the reported 10 GB crossing or a leak. Windows provides a variable [per-process memory budget](https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_4/ns-dxgi1_4-dxgi_query_video_memory_info). Compare usage and budget at the same timestamp and distinguish process usage from total GPU usage.

The [automatic pool](crates/larp-gpu/src/pager.rs#L159) started at 2,000 MB for Series S versus the title's 3,977 MB, then grew in 256 MB steps to 3,280 MB. [Pressure](crates/larp-gpu/src/cardmem.rs#L320) reached level 3 with `card_over=false`. Even 2,735 / 2,736 MB leaves almost no pool space. The pager's `refused=8448` counts refusals during a reporting interval across several conditions. It does not establish 8,448 failed VRAM allocations. Pool growth can raise usage after a burst. Only a repeat showing continuing growth under comparable load can distinguish retention from a leak.

## What to take from amd-4.7.4

Reviewed the [release notes](https://github.com/iceboerg00/larp-amd/releases/tag/amd-4.7.4) and [30-file comparison](https://github.com/iceboerg00/larp-amd/compare/amd-4.7.3...amd-4.7.4) against this fork. The release contains no general VSync fix, broad scoped barrier conversion or VRAM allocator redesign.

| Priority | Change | Recommendation for this fork |
|---|---|---|
| 1 | Night-window flicker | Port the post-dispatch ordering fix for window culling independently. Cover direct and indirect dispatches and counts. Compare the same lit buildings in motion. |
| 2 | Ray traversal stability | All seven retired compute replacements were loaded in this session. Execution and hangs remain unproven. Bring over the stale DXIL and views exclusions alongside removal of the packaged files. Test the ray start-distance clamp, regenerate the affected shaders offline and check glass, water and interiors. The release warns of roughly one-third recompilation for a stock update. |
| 3 | Audio | Review Opus decoder workers and command ordering, buffer reuse, XMA packet continuity, MMCSS, DSP convolution and audio diagnostics together. The release has an offload opt-out and a separate opt-in for async DSP. Measure crackle and mixer stalls during driving before attributing FPS loss to audio. |
| Conditional | Pipeline waits | Eligible indirect draws with no memory writes can honor a finite budget. The current full-wait configuration sets no positive [opt-in budget](crates/larp-gpu/src/pipeline/make.rs#L710). Keep full waits for parity. |
| Conditional | Sampler bias | The release changes the default when secondary bias is active. Our [sampler](crates/larp-gpu/src/sampler.rs#L34) already returns zero extra offset because [render_ratio](crates/larp-gpu/src/dlss.rs#L1522) always returns None. The log shows first 0, second −1.585 and host −1.585. There is no additional −1.585 here. Forcing `MIP_BIAS=off` on this path should change nothing. |
| Lower | Other fixes | Two local-light shadow rules for Wave32 and an LDS change merit separate shader tests. Keep Wave64 for this baseline. Also review automatic DualSense prompts and build ID logging. Check the packaged updater's 403 handling and controls.ini path changes separately from the Rust diff, preserving the custom launcher. |

## Presets and the next gameplay test

The last run used **Series S 1080p FSR Quality** with HDR, FG off and a 30 FPS cap. The current saved files already show **Series X native 1080p, 60 cap**. The launcher's preset definitions live in `bin/launcher2.ps1` around line 1279. Editing the standalone preset INIs alone will not update those buttons. Applying a preset resets picture settings and replaces Advanced. The 30 FPS labels describe targets. The cap cannot enforce a minimum.

1. Finish the 7A Route 1 control first. For a clarity reference, separately try that native Series X preset at 30 FPS, keeping TAAU, Wave64 and FG off. Compare moving car paint, wet roads, glass, rain and edges at the same camera position. A static FPS plot cannot establish visual parity.
2. Repeat the chase with the original S 1080p preset. Note the time of each dip and preserve both play logs before relaunching. Capture frame times, GPU busy time, process memory and budget through recovery. Check for frames over 33.3 and 50 ms.
3. For a performance tradeoff test only, change local shadows from high to medium. The preset raised local shadows and tessellation from low to high, directional shadows from medium to high, reflections from low to medium and vehicle textures from medium to ultra. Mirrors and people textures were already high and ultra respectively. Keep reflections and textures fixed for the shadow test. Reject visible loss if parity is required.
4. If pressure recurs with headroom, test `STREAM_FLOOR_MB=3072` separately on Series S. Raising the floor can increase usage. Skip this test near the card budget. For a separate clarity comparison, S 1440p Quality starts at nominal 960p, about 78% more input pixels than 720p, and resets the S 1080p overrides. It changes more than resolution.
