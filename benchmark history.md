# Benchmark History — RX 6750 XT

> **17 December 2026.** Reference is Series X, 1920×1080 TAAU, 60 FPS cap and FG off. Keep it separate from Play, constrained-budget runs and GPU profiling.

## Pass 12 · 8.4 Gameplay crash (`1440p Refined Balanced`) · 17 December 2026

**Observed GPU device hung (`0x887A0006`, exit `-2005270523`) on `8.4 FE719C73` during `1440p` gameplay.** Snapshot archived in `target/incident-20261217-2303-play84`.

| Field | Observed value |
|---|---|
| Session & Settings | `2026-12-17 17:20:04–17:33:56 UTC` (`~14 min`), Series X `2560x1440` FSR Balanced, `30 FPS` cap, `VSYNC=1`, `EVEN_PACING=1`, `ANISOTROPY=16`, `CARD_BUDGET_MB=10240`, `HEAP_DIRECT=1` |
| Memory state before fault | Sustained `level=4` (`17:30:41`–`17:33:43`) -> `level=3`; `card_mb = 8,962–9,359` vs `target_mb = 9,383` (`system_budget_mb = 9,686`); `moved = 5,139` (`919 MiB` compacted), `dropped = 5,473`, `no_room = 197`, peak interval refusals `1,741,905` |
| DRED & Fault | `page fault at 0x423241000` (between host copies `0x415350000` and `0x42fe40000`); `10` submissions in flight (`265305`–`265315`); breadcrumbs completed through `Some(63)` / `3/3 None`, stopped at `list 64` `0/11` `[compute 3e7c51f5a390d0f0]` |

- **Root gaps in `8.4 FE719C73`:** `8.4` predates the verified `Pass 10A` deferred-recording lifetime fix (`list/thin.rs` descriptor snapshots pinning target/clear resources until translation, `draw.rs` reuse allocation checks, `host.rs` removal check before `FINISHED`) and `Pass 10C` upload reservation fix (`pieces/pending.rs`). Under `1440p` `level=4` compaction churn (`5,139` moves / `no_room=197`), unpinned deferred release or stale state is a direct fault hazard. Deploying the clean `10A + 10C + 11 + keep_shown_owned` build (`mirror_pool` reverted).
- **Pass 12 follow-up (code-only, no new benchmark run yet):** Added `descriptor::remake_batch` and moved `Host::texture_send`/`Host::mips_send` drain remakes to batched calls, preserving handle order and skipping adjacent duplicate remakes inside the same drain window.
- **Pass 12 follow-up (code-only, no new benchmark run yet):** Added per-list `fed_table_srv_cache` reuse in `draw::State` for repeated staged fed-heap table records (`BYTES_IN_HEAP`), removing repeated fed-heap lookup/hold work across repeated table walks on the same host list.
- **Pass 12 follow-up (code-only, no new benchmark run yet):** Added per-list descriptor record decode cache (`bundle_record_cache`) in `draw::State` so repeated table-walk `record_from_words` decodes on the same host list reuse cached results.
- **Pass 12 follow-up (code-only, no new benchmark run yet):** Extended descriptor decode cache reuse to the const-check table walk path (`snapshot.entries[...]`) so diagnostic table verification follows the same per-list decode fast path.
- **Pass 12 follow-up (code-only, no new benchmark run yet):** Added `bundle_record_mru` (single-entry MRU) on top of `bundle_record_cache` to short-circuit repeated immediate descriptor decode lookups in hot table-walk paths.
- **Pass 12 follow-up (code-only, no new benchmark run yet):** Marked Pass 12 P0 CPU/GPU submission fast-path carry-over as complete in the worklist after finishing staged memo/cache/remake/copy-batch/thin-list/mip-sent fast-path wiring and cache-path extensions.
- **Pass 12 follow-up (code-only, no new benchmark run yet):** Switched diagnostics shard selection (`list::recording_shard`) to SplitMix64-mixed assignment to reduce shard collision bias under concurrent recording threads.
- **Pass 12 follow-up (code-only, no new benchmark run yet):** Added `LARP_DESCRIPTOR_PARK` descriptor-reader parking toggle (default on) for contention bisecting while preserving current parked-reader behaviour as default.
- **Pass 12 follow-up (code-only, no new benchmark run yet):** Tightened warm-start PSO prewarm selection: quad-history expansion now contributes base keys only (no synthetic base+variant double prewarm), and predicted prewarm additions are capped to `60%` of the remaining keep-drawn budget to reduce startup over-prewarm pressure without dropping real drawn-history keys.
- **Pass 12 follow-up (audit-only, no new benchmark run yet):** Re-verified that autosaves are already off the game thread by default (`LARP_ASYNC_SAVES=1`), `View+Menu` overlay toggle remains opt-in (`LARP_OVERLAY_PAD_CHORD=1`), and RT hold rearm is load-sensitive (`LARP_RT_HOLD_FRAMES`) rather than menu-gap driven, matching the crash-safety + visual-parity constraints.
- **Pass 12 follow-up (code-only, no new benchmark run yet):** Added `LARP_PACK_COPIES` guarded fast-path in `Host::copy_send`: default-on for AMD adapters below `17 GiB` VRAM (overrideable), using direct in-order emission for batches with at least `4` small (`<=64 KiB`) heap copies to one destination heap while leaving all other copy classes and larger/mixed batches on the existing span planner.
- **Pass 12 follow-up (audit-only, no new benchmark run yet):** Confirmed the VRAM/copy bucket already includes working counterparts for `LARP_COPY_SLAB_REUSE` (zero-on-reuse queue + copy-queue clears), `LARP_RESIDENCY_PRIORITY`, `LARP_PAGING_SHED` (`50 ms` heartbeat), `LARP_TRIM_LIST_BUFFERS`, `LARP_GROW_COUNTS_COPIES`, and 3-block texture-heap compaction slack (`192 MiB` at 64 MiB block size).
- **Pass 12 follow-up (code-only, no new benchmark run yet):** Ported stale RT-table retirement (`#2892`): when a top-level structure ends (`rt::ended`), matching heap-slot records are cleared and remade immediately (empty top-level fallback) so stale structure views are not kept alive until a later title descriptor rewrite.
- **Pass 12 follow-up (code-only, no new benchmark run yet):** Ported fast aligned geometry-release lookup (`#2844`) in `pieces::released`: fully covered `REACH` partitions skip per-piece overlap checks while edge partitions keep exact overlap filtering; release address sets remain deduplicated and sorted as before.
- **Pass 12 follow-up (audit-only, no new benchmark run yet):** Confirmed strip-based BCPack decode is already implemented and active (`larp_formats::bcpack::decode` decodes in `STRIP` chunks with strip sink handoff; `dstorage::unpack` routes BCPack requests through that decoder), so no extra decode port was applied.
- **Pass 12 follow-up (code-only, no new benchmark run yet):** Reduced DirectStorage worker-side decode overhead in `dstorage.rs` by switching reusable scratch buffers to write-first uninitialized reuse (`ScratchBuf::take_for_write`) on file-read and zlib-intermediate scratch paths, avoiding per-request zero-fill on buffers that are fully overwritten before read.
- **Pass 12 follow-up (code-only, no new benchmark run yet):** Reduced DirectStorage persistent-store hit overhead in `dstorage/store.rs` by switching reader scratch growth for cache-hit record reads to write-first uninitialized length setup before `read_all_at`, avoiding zero-fill on enlarged scratch buffers while preserving bad-record rejection paths.
- **Pass 12 follow-up (audit-only, no new benchmark run yet):** Confirmed persistent DirectStorage ZLIB disk cache was already present (`dstorage::store` + `dstorage::inflate_cache`, with `LARP_DSTORAGE_CACHE_GB` / `LARP_DSTORAGE_ZLIB_CAP_MB` / `LARP_DSTORAGE_STORE_ZLIB` controls), so this carry-over now focuses on remaining packfile/XMA-specific work.
- **Pass 12 follow-up (audit-only, no new benchmark run yet):** Confirmed uninitialized decode-buffer handling was already active where safe (`inflate_cache::inflate_uninit` + `libdeflate` `zlib_uninit`) and is now complemented by write-first scratch/read-buffer reuse changes, closing that sub-item without changing decode semantics.
- **Pass 12 follow-up (code-only, no new benchmark run yet):** Added persistent pipeline-blob disk index sidecar (`blobs-index-v1.bin`) in `pipeline/blobs.rs` (atomic save/load, fallback scan) so warm-start blob presence checks can reuse indexed keys instead of always rebuilding from directory metadata scans on large caches.
- **Pass 12 follow-up (code-only, no new benchmark run yet):** Added packed shader-cache storage (`shaders.data` + `shaders.index`) in `larp-pipeline` and switched `shader_cache.rs` to byte-based packed cache reads with decode-failure eviction fallback, reducing loose-file churn and startup file-system fanout for translated shader entries.
- **Pass 12 follow-up (code-only, no new benchmark run yet):** Added packed pipeline-blob sidecar storage (`blobs.data` + `blobs.index`) with startup index load and packed-read fallback in `pipeline/blobs.rs`, while retaining existing loose-blob compatibility paths.
- **Pass 12 follow-up (code-only, no new benchmark run yet):** Ported remaining XMA carry-over decode-path optimizations in `larp-formats::xma`: cached 64-bit lookahead reuse in bitstream reads (`Bits`) plus runtime AVX2+FMA overlap fast path (`window_overlap`) with scalar fallback and focused parity tests.
- **Pass 12 follow-up (code+docs, no new benchmark run yet):** Added repeatable LLVM PGO build workflow tooling (`tools/build-pgo.ps1`) and README instructions for instrumented/profile-use release builds (`profile-generate` -> `llvm-profdata merge` -> `profile-use`).
- **Pass 12 follow-up (audit-only, no new benchmark run yet):** Re-audited remaining shader/visual parity carry-over items and confirmed active coverage for water local-light dark strips (`6f225b641c5b0708`), sun-tile direct-light guard paths, empty-join skip defaults, and RT/shadow sync hashes (`559d9f0184e15fe3`, `a1bf269d5b19f025`) in current translator/runtime rules.
- **Pass 12 follow-up (code-only, no new benchmark run yet):** Added a pre-claim commit-headroom recheck in pipeline workers (`pipeline/make.rs`): workers now re-run forced commit gating immediately before queue claim (with lock release/reacquire discipline), closing the low-memory race window between periodic checks and actual claim.
- **Pass 12 follow-up (code-only, no new benchmark run yet):** Added low-memory lazy startup defaults in pipeline scheduling: `LARP_LAZY_PIPELINES=auto` now defaults startup hold to `drawn` only on `<=24 GiB` RAM hosts, while keeping existing `all` behavior on higher-memory systems unless explicitly overridden.
- **Pass 12 follow-up (code-only, no new benchmark run yet):** Added `LARP_LAZY_ONLY=1` mode to skip startup/listed queueing and creation-time queueing, so PSO work is queued only on draw/dispatch demand (family prefetch disabled in this mode) to reduce startup pressure spikes.
- **Pass 12 follow-up (code-only, no new benchmark run yet):** Added conservative shader MEMFENCE pass bit (`32768`) and wired barrier coalescing behind it (still included in default `ALL` optimization pass mask), with pass-selection test coverage updated accordingly.
- **Pass 12 follow-up (audit-only, no new benchmark run yet):** Kept separate mip-tail donor reuse as retired/superseded for this branch: current `mips.rs` already reuses exact kept textures (`Store::find`) and retained levels via on-card copies at change completion; partial-tail donor reuse across different first-mip shapes would require front-end read-shaping changes to stay crash-safe and is therefore not force-ported here.
- **Pass 12 follow-up (code-only, no new benchmark run yet):** Added startup shader pre-translation (`LARP_STARTUP_PRETRANSLATE`) from listed pipelines with unique-shader deduplication, warm-cache short-circuiting, and manifest/list safeguards.
- **Pass 12 follow-up (code-only, no new benchmark run yet):** Ported host-list reset/close hardening (`#3348`): `draw::State::reset_clean` + `list` fresh-state reset fast path and eager-close default (`LARP_DEFER_CLOSE=0`, opt-in defer with `=1`).
- **Pass 12 follow-up (code-only, no new benchmark run yet):** Added shared fence wait hardening (`host/fence_wait.rs`, `#306`) with stale-event wake handling, fallback polling on event registration failure, and explicit device-removed fail-closed checks.
- **Pass 12 follow-up (code-only, no new benchmark run yet):** Added deferred descriptor-view slot return pacing (`LARP_SLOT_PACE`, `#299`) using a soft per-frame wall-time budget shared by defer/send drainers while preserving overflow and ordering guarantees.
- **Pass 12 follow-up (code-only, no new benchmark run yet):** Added optional mip burst/reuse controls (`LARP_MIP_BURST`, `LARP_MIP_REUSE`, `#301/#300`) tied to growth headroom and short keep-protection windows; defaults remain off to avoid baseline FPS/visual drift until on-hardware validation.
- **Pass 13 follow-up (code-only, `0%` shader rebuild, 18 Dec 2026):** Landed 8 verified frametime/contention fast paths across `larp-gpu` and `larp-hle`: restored `LARP_DEFER_CLOSE=1` default while keeping `HostList::clean` + `State::reset_clean` (`#4111`, avoiding `#3348`'s `+6.5%` city draw-bin regression), per-thread `OwnSlot` Dekker lock-free `title_memory_reading` (`#3431`, ~8% submit-thread layer CPU win), `copy_spans` sorted disjoint-prefix fast path (`#3396`), `queue::drain_held` ready `Held::Run` coalescing (`#4089`), lock-free `texevents` `SHOWN_COUNTS` slot-teardown filter (`#4088`), inline `SmallVec<[u16; 4]>` mip-piece bitmasks under `MIPS` lock (`#2764`), lock-free 64 KiB DirectStorage `InFlightDestinations` pager probes (`#3331`), non-diagnostics `HostPipeline::state` skip (`#2745`), and 512 B `LARP_HEAP_DIRECT` tracking stripes (`#4173`, preserving `idle_for_write` safety).
- **Pass 14 follow-up (code-only, `sysOpt.md`-verified, `0%` shader rebuild, 18 Dec 2026):** Landed Pass 14A (`detile_gpu.rs` fullest-fitting active scratch arena selection + `mips.rs`/`streamed.rs` 16-frame `ReleaseWindow` near-target unused-mip trim), Pass 14B (sub-range `OwnedSend { at }` + zero-alloc 4 KiB `blake3` striped `LARP_OBJECT_STRIPED` in `shadow/objdirect.rs` + opt-in `LARP_FIRST_SEND_RETRY=1` in `shadow/first_retry.rs`), and Pass 14C (opt-in 64-way lock-striped ReBAR fast path `LARP_HEAP_DIRECT_FAST=1` in `heapfeed/direct.rs` + `heapfeed.rs` while keeping Pass #6 `idle_for_write` default intact when unset); all new runtime switches registered in `manifest.rs` `RUNTIME_ONLY` and documented.
- **Pass 14D follow-up (1440p long-play crash hardening on `91e111e` `0x887A0006` / `0x67e8aa000`, `0%` shader rebuild, 18 Dec 2026):** Closed three lifetime/state races uncovered from the 18m 46s `1440p` (`1.5x` distance, `LARP_ASYNC_COMPUTE=1`, `peak_card_mb = 10,459 MiB`) DRED dump: (1) `rt::ended` now retires `EndStructureSlots` after in-flight GPU submissions and routes RT slot remakes through `descriptor::remake_structure` under `made_locks` so slots reused for buffer/texture views are never wiped to null mid-flight during RT unloads (`RayTracing` `717 -> 635 MiB`); (2) `mips::Store::find` now requires `s.hosted.ready()` before handing out a stored texture so un-drained `COPY_DEST` entries cannot leak through a fresh handle; (3) `poolheap::send` now orders alias-pool 64 KiB tile mappings behind active `COMPUTE` flights (`tiles_send(true, ...)`) before `small_send` copy-queue uploads.
- **Pass 15 follow-up (code-only upstream merges from `vodka v0.8.0` + `vodka-rdna v1.4.2`, `sysOpt.md`-verified, `0%` shader rebuild, 19 Dec 2026):** Merged AMD/RDNA 2-compatible runtime stability and CPU prep/streaming improvements without touching shader/PSO cache keys or Reference benchmark settings: (1) `indirect.rs` splits `0f303afc7d91c03a` (`65,536` groups at any resolution), `1a90e86251be0059`, and `731a39171b568298` (`<=65,535` parts, `skuza-oss/vodka#4224`; `barriers::title_groups` / `sync_wait` already record directly onto `list.list7` in this tree); (2) `host.rs` clears `card_declared`/`card_closed`/`card_fills` in `HostList::clear()`, resets `texlevels` on `HostList::drop`, switches `card_back` `seen` sets to `FastSet`, and serializes concurrent `0x887A0006` DRED reporting via `DredGate` + `25 ms` hw-DRED empty-output retry (`d96453a325`, `68bff35d45`, `03bb7da03c`, `28398694f6`); (3) `shadow.rs` + `watch.rs` port selective `#4270` re-entrant-safe zero-alloc `Scratch` (`WATCH_SCRATCH` + `MARKS_SCRATCH`) and `writes_marked_into` / `writes_guarded_marked_into` (`b86717595c`, excluding scheduler/order changes); (4) `pager.rs` holds released/trimmed 4 KiB slots on shared small pages while DirectStorage reads still write them (`c21b51c3bb` / `#4232`); (5) `record_room.rs` + `hooks.rs` + `manifest.rs` expand the draw record pool `20,000 -> 40,000` in unused committed frame-heap space and guard full-pool null writes (`LARP_RECORD_POOL` in `RUNTIME_ONLY`, `64ecb2a40e` / `#3802`); (6) `resource.rs` caches normalized `TextureDesc` layouts in 1024 × 4-way `LayoutShard`s (`a389ba2b79`), `mips.rs` detiles CPU-readable mip 0 once per slice (`3377e4e915`), `dstorage.rs` validates file bounds up front and reads plain files directly into held mip buffers (`7971c019b5`), and `mip_bias.rs` classifies comparison samplers via `Filter` reduction bits (`9719ac4978`, no-op when `offset == 0.0`). On-hardware frametime/stability A/B pending next RX 6750 XT build (`[HYPOTHESIS]` until measured over 3+ warm passes).
- **Pass 16 follow-up (RDNA 2 shader stability, compute scratch-spill elimination & night-GI pass, 1-time shader cache rebuild, 19 Dec 2026):** With shader cache rebuild authorized for bit-exact / correctness-verified RDNA 2 wins, landed: (1) `LARP_LOOP_FOLD=barriers` (`lower.rs`, `emit/mod.rs`, `VGLALALA/vodka-rdna#336`) folding jump-closed loop iteration-limit exits before `s_barrier` in mesh/compute shaders so stopped lanes never `return` early and hang the RDNA 2 WGP with `0x887A0006`; (2) `LARP_LOOP_TAILS` (`emit/bitcode/tails.rs`, `VGLALALA/vodka-rdna#196` + `skuza-oss/vodka#4113`, preserving `Inst.flags` / `FMF_ARCP`), duplicating eligible side-entered loop join tails (`+25%` budget with full rollback; offline RGA on RDNA 2 driver `32.0.21045.35002` cuts compute scratch-spilling shaders `52 -> 8` / `87,712 B -> 1,392 B` and 256-VGPR shaders `65 -> 1`); (3) `LARP_CSE_LOCAL=bools` default on RDNA 2 (`opt.rs`, `skuza-oss/vodka#4113`), keeping pure `i1` `and`/`or`/`xor` CSE block-local (equivalent SSA, `dxsim` 28/28) to avoid `amdxc64.dll` miscompiling cross-block `i1` masks in `5a51983c7d66607b` / `a53a7977fe762268` (`CS_IrradianceCache_Shade`, RX 6800 night GI `15.9 -> 0.29 ms/frame`); (4) `StaticSampler::from_words_for` (`bee70e658d`, fixing min-sampler `0x100 | 0x80 -> 0x180` shadow PCF bug) and `CS_TemporalResolve2_Water` / `CS_GenerateRayCoords` data-race & screen-edge bounds fixes (`215ce9c25c`). Kept IEEE float rounding (`FAST_FP`) and `dead_old` untouched (`visual impact: none`). Bumped `key::EPOCH` `2 -> 3` and keyed all switches/revisions cleanly.
- **Pass 17 follow-up (Preset/INI/Launcher bottleneck removal, PS5 Pro presets, `LARP_HAIR_TILE_SHADOWS` & verified `d869f10` release build, 19 Dec 2026):** (1) Removed the artificial `CARD_BUDGET_MB=9600` cap (`Figures::target() = 9,300 MiB` < normal ~9.5 GiB Series X usage on 12 GB RX 6750 XT) across Play presets, `launcher.ini`, and `launcher.series-s-1440p.ini` while keeping `Reference` / `Benchmark` presets untouched for fair A/B comparison; (2) optimized `launch2.ps1` (`<2 ms` `[IO.File]::CopyTo` log append, parallel `Enter-VramSaver` graceful closes under one shared `2 s` timeout, 24h WMI hardware log cache); (3) added 4 **PS5 Pro** presets (`1440p Balanced`, `1440p Quality`, `1080p Quality`, `1440p Balanced + 2x FG`) + `settings.ps5-pro.1440p-play.ini` and redesigned `launcher2.ps1` `Show-Presets` (`35/35` automated states verified in `tools/test_launcher_presets.ps1`); (4) ported `apps/larp/src/hair.rs` (`LARP_HAIR_TILE_SHADOWS`, `vodka-rdna` `cb8e29b5b8`, `0%` shader rebuild, registered in `manifest::RUNTIME_ONLY`) so backlit hair gets sun tile shadows at retail `rt_local_shadows=low`; (5) audited `VODKA v0.8.1` (launcher-only) and `Victory Bogdy v2.7.0` (`NOTICE.md` / `171c919d`: all applicable AMD/RDNA 2 engine work already covered); (6) verified clean `cargo build --release -p larp` at `d869f10` on the RX 6750 XT gaming PC.
- **Pass 18 · `[MEASURED]` 2h 21m 32s Soak Analysis (`0556093` `plasy.txt`) & Bottleneck Closure (19 Dec 2026, `0%` shader rebuild):**
  - **`[MEASURED]` 2h 21m 32s (`354,919` frames) Gameplay Telemetry (`d869f10` on RX 6750 XT, Series S `1080p` FSR Quality on `3840x2160` HDR10 swapchain, FG off, VSync off, RAM @ `4800 MT/s`):** **Zero crashes (`0` `0x887A0006`, `0` dropped draws)** — 50-min crash eliminated; warm startup hold `7.5 s` (`4,021` drawn + `1,460` compute PSOs). Steady 40-min window (`09:10–09:49`) delivered **`43.4–44.7 FPS` (`22.5–23.3 ms/frame`)**, `27.5–29.3 ms` P99, `2.79–2.93 ms` CPU `prep_ms`, `99.1–99.6%` GPU busy. Full-session (`1,402` windows `>= 2,500` draws) median `39.9 FPS` (`25.1 ms`), P99 `31.9 ms`, worst window `20.9 FPS` (`47.7 ms`).
  - **Root causes of ~2-second freezes & jitter uncovered in `plasy.txt` (`[MEASURED]`):** (1) Running on Series S (`ceiling_mb = 3,977 MB`, plus `pager.rs` `auto_ceiling` clamping `<14 GiB` cards to `physical / 3 = 4,080 MB` even on Series X) caused `440,192` refused maps per 5 s (`reason = "blocked_ceiling"`) at `09:53–09:56` and `10:37` while **`952 MB` of VRAM sat unused** (`card_mb = 9,074 MB` vs `target_mb = 10,027 MB`), triggering `21,526–90,505` mip churn (`mip_max_ms = 269 ms`), `sending textures = 26–56 ms/frame`, and ~2-second world freezes (`10:37:31–10:37:33`: `draws` `9,019 -> 424`, `GPU busy` `96% -> 38%`); (2) `LARP_HEAP_DIRECT=1` without `HEAP_DIRECT_FAST=1` hit only **`0.08%` in-place** (`7,305` median / `22,078` max writes/frame `40.6 MB/frame` rejected as `heap busy` under one global mutex while all 8 shards were disabled); (3) uncapped `36–44 FPS` with `FG=off` on a 4K display produced `7.9–13.9 ms` p95 frame-to-frame swings; (4) BIOS XMP/EXPO was off (`4800` vs `5600 MT/s`) and `vram_saver` was off (`dxgi_budget = 10,350 MB`).
  - **Fixes landed in Pass 18 (`0%` shader rebuild):** Raised `pager.rs` `auto_ceiling` on `11..14 GiB` GPUs to `7/16` physical VRAM (`5,355 MB` on RX 6750 XT, live-guarded every frame by `card + 128 MiB <= target`) + `LARP_STREAM_CEILING_MB`; ported `skuza-oss/vodka` `218c354300` (`LARP_FRAME_CATCH_UP=1` in `frame.rs`), `#4381` (`cardmem.rs`/`mips.rs` mid-frame sample refresh), `#4360` (`LARP_WINDOW_FENCE` `Wait::WindowMask` in `barriers.rs`/`draw.rs`), `v0.8.x` `clamp_direct_dispatch` (`<= 65,535`), `fsr.rs` skipped-frame `gap` reset, and `xma.rs` quant-step boundary fix; pre-configured `launcher.ini` + `settings.series-x.1440p-fg-play.ini` to **`Series X - 1440p Balanced + 2x FG`** (`vram_saver = on`, with `HEAP_DIRECT_FAST=1` initially enabled in `d114e75`, then superseded by `b8286b3` disabling `HEAP_DIRECT`/`HEAP_DIRECT_FAST` across Play presets in favor of safe 8-shard `written_sharded`).
  - **`[MEASURED]` Pass 18 Binary Verification Run (`a16afe7` `presets/play.txt`, `54m 09s` / `123,843+` frames on `d114e75` `larp.exe`, `2560x1440` FSR Quality `1712x960` internal, FG off, old `launcher.ini` still on Series S @ `4800 MT/s`):** Even before syncing `launcher.ini`/`launcher2.ps1`, `d114e75` completed `54m 09s` with **`0` crashes (`0` dropped draws)**, **`5.4 s` warm PSO hold**, **`0` 2-second freezes**, **`0` post-load windows `> 100 ms`** (max single frame `95.5 ms` across 53m20s vs `17` windows `> 100 ms` + 2s freeze previously), **`99.7%` mean / `100%` median GPU busy**, **`2.20 ms` median CPU `prep_ms`** (`-44%` vs `3.90 ms`), **`4.8 ms` median p95 frame-to-frame delta** (`-39%` vs `7.9 ms`), and **`36.8` median / `37.4` mean (up to `48.1`) raw FPS** at `+78%` higher internal pixel count (`1440p Quality`). Host DDR5 since raised `4800 -> 5200 MT/s`.
- **Pass 20 (Dec 20 upstream port: `6a711dc1`, `bc305154`, `08c8d048`, selective `3a3b2f31` GPU passes & VB `V3.0.0` audit, 20 Dec 2026, 1-time shader rebuild):**
  - **Deployed binary:** `target\release\larp.exe` -> `E:\Archives\larp-amd-4.7.3 - Amit\bin\larp.exe` (`SHA-256: 1576CDFB82BF0E88A8CCCFF321DFC3D03DD5F67463776FD73B38067F72A6AD52`, Pass 19 `62C0D07A` backed up at `bin\larp.pre-pass20-62C0D07A.exe.bak`). Presets (`37/37`) and `git diff --check` clean.
  - **Phase A (`0%` shader rebuild):** `vodka-rdna 6a711dc1` (`barriers::card_copy_before`/`card_copy_after` enhanced buffer barriers replacing legacy UAV barriers on `card_constants_padded` non-scoped path + opt-in `apps/larp/src/rain.rs` `LARP_RAIN_FIX`); `vodka-rdna bc305154` `sharpen::trim_disabled()` idle scratch texture cleanup at present; Victory Bogdy `V3.0.0` batched fence-release audit (`LARP_RETIRE_RELEASE_BATCH`, default `4096`, bounding release-only `RETIRED_RELEASE` drops per `bury()` while keeping `RETIRED` completion callbacks like `rt::Remake` 100% synchronous); `vodka d3491718` (`#2997`) audit kept AMD `workers.min(8)` cap intact to preserve `amdxc64` crash safety (`larp #208`).
  - **Phase B (1-time shader rebuild, all `DirectConstant` root SRV & RDNA 2 fixes intact):** `vodka-rdna 08c8d048` (late `branch_on_plain_conditions()` + 64-step xor guard, `LARP_SUN_TILE_PACK`, `LARP_CUBE_ARRAYS`, `LARP_ROUNDED_POINT_SAMPLES`; `shaders/replace/02737aba304c298a.compute.hlsl` already guarded locally) and selective `vodka-rdna 3a3b2f31` (`#410`) / `VODKA 0.8.1` GPU passes (`LARP_EARLY_DEPTH_RECOVER`, `opt/guarded.rs` `LARP_LIGHTING_GATES`/`LARP_WAVE_FAST_SKIP`/`LARP_LOOP_LIGHTING_GATES`/`LARP_PIXEL_WAVE_SKIP`, `LARP_REMATERIALIZE`, `LARP_SCHED_LOADS`, `LARP_GFX_REG_OPT`). `LARP_PINGPONG_EXCHANGE` absent locally; `FAST_FP` kept off.
  - **Verification:** Full workspace `cargo test --release --offline`: **`1,469 passed; 0 failed; 59 ignored`** (`larp` 53+1i, `larp-core` 29, `larp-deflate` 1, `larp-formats` 62+6i, `larp-game` 72, `larp-gpu` 697+36i, `larp-hle` 293+5i, `larp-loader` 11, `larp-pe` 0, `larp-pipeline` 1, `larp-shader` 250+11i, including `dxil.dll` validation of `wave_fast_skip_compute_shader_passes_dxil_validation` and `pr3145_tests::every_pass_leaves_what_random_programs_store`). LLVM PGO requires installing `llvm-tools-preview` (`llvm-profdata` absent from current sysroot/PATH) before running `tools/build-pgo.ps1`.
- **Pass 19 (`b8286b3` + test/sync closure · `v0.8.1` VRAM, Water Alias, RT Visibility & Safe-Write Hardening, 20 Dec 2026, `0%` shader rebuild):**
  - **Code & preset changes (`b8286b3`):** Landed `LARP_PLACED_UNMAP_EVICT` (`resource.rs`, `pager.rs`, `descriptor/stage.rs`, `texevents.rs`, `cardmem.rs`) to evict placed textures on pager unmap + `LARP_TEXTURE_AT_CACHE=1` opt-in weak TLS cache (`resource/texture_at_cache.rs`); `LARP_LAZY_DEPTH_PLANES` (`OnceLock` depth-plane twins in `resource.rs`/`host.rs`) + `is_target_capable` guard in `HostTexture::drop`; `AliasPolicy` (`LARP_ALIAS_OWN=26`, `R11G11B10_FLOAT` water isolation in `poolheap.rs`) + `WAR`/`RAW` `alias_writes` barriers in `texture.rs`; `slotfree.rs` swapchain-depth waits (`frames_for(swap_buffers())`), `may_stamp()`, and removing early unstamped `LIMIT` eviction; `rt.rs` `#3295` `Recorded`/`Earlier` cross-list visibility, `LARP_RT_SLAB_MB` + `LARP_RT_COMPACT_SEGREGATE`, `#6204` position-copy wait, and opt-in `LARP_RT_SCOPED_BARRIERS=1`; hardened `heapfeed/direct.rs` (`!idle(...)`) and removed `HEAP_DIRECT`/`HEAP_DIRECT_FAST` from Play presets/INIs (`37/37` preset states passing `tools/test_launcher_presets.ps1`).
  - **Test & verification fixes:** Resolved broken test builds in `host/copy_stream.rs` (`#[derive(Clone, Copy)]`), `list/thin.rs` (`fresh_state: false`), `emit/bitcode.rs` (removed duplicate `#[cfg(test)] Module::reached`), `larp-deflate/src/lib.rs` (fixed `HELLO` compressed stream test vector), `pipeline/make.rs` (`COMMIT_LOW` headroom inputs), `watch.rs` (`read_listed_now` end address), and `dstorage/inflate_cache.rs` (updated `allocate_output` & `serve_with_limit` tests). Verified full workspace `cargo test --release --offline`: **`1,445 passed; 0 failed; 59 ignored`** (`larp` 38+1i, `larp-core` 29, `larp-deflate` 1, `larp-formats` 62+6i, `larp-game` 72, `larp-gpu` 696+36i, `larp-hle` 293+5i, `larp-loader` 11, `larp-pe` 0, `larp-pipeline` 1, `larp-shader` 242+11i). Built `--release -p larp` (`target\release\larp.exe` -> `E:\Archives\larp-amd-4.7.3 - Amit\bin\larp.exe`, SHA-256 `62C0D07AD3A9ACC26327D2E10EA980CFD5285EA899926299A28C32C5D9617F6F`, old `63A0D306` backed up at `bin\larp.pre-pass19-63A0D306.exe.bak`), synced `launcher2.ps1`, `launch2.ps1`, `launcher.ini`, `options.ini`, and `presets\*.ini`, and verified **`37 preset states passed`** via `tools/test_launcher_presets.ps1`.

## Pass 11 · Ref11_F66E · 17 December 2026

**Clean completion, no measurable throughput win over 8.4 (`FE719C73`).** Archived in `profiles-7c/Ref11_F66E`. Built from the combined 10A + 10C + Pass 11 workspace (`F66E8AA81304558C59112AE4F226C4550EEF996187ACDB860128D0ED58C15D41`), launched from the GUI Benchmark tab (`route = all`, Series X 1920×1080 TAAU, 60 cap, FG off, `NO_MODS=1; DISPLAY_SIZE=1920x1080; HEAP_DIRECT=1`, `hdr = on`, driver `32.0.21045.35002`, `0` shader rebuild). Ride 1 (cold `14:58:35`) logged `37.65 FPS` (`20.59 / 14.70` lows, `42.648 ms` P99, `camera_off_most = 6,616.77 m`) and is excluded from the warm comparison below.

| Session | Build | Warm rides | Warm FPS | 1% low | 0.1% low | P99 ms | Slow sec /112 | `26–31s` slow /12 | Host `prep_ms` | Headroom MiB | Refusal deltas |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `Final84_A` | `FE719C73` | 2 | 35.425 | 24.035 | 21.290 | 38.784 | 12 | 4 | 4.660 | 637 | 7,261 |
| `Final84_S` | `FE719C73` | 2 | 36.060 | 24.395 | 21.580 | 38.141 | 10 | 7 | 4.820 | 666 | 3,729 |
| `Final84_A2` | `FE719C73` | 2 | 34.720 | 23.575 | 21.775 | 40.384 | 12 | 5 | 5.080 | 616 | 14,376 |
| `Final84_S2` | `FE719C73` | 2 | 34.070 | 22.040 | 16.980 | 40.947 | 18 | 7 | 5.175 | 501 | 11,397 |
| `Ref10_HD1_A1` | `FE719C73` | 2 | 35.830 | 23.965 | 21.725 | 38.834 | 12 | 8 | 4.595 | 815 | 8,048 |
| `Ref10_HD1_A2` | `FE719C73` | 2 | 34.775 | 22.700 | 19.145 | 40.476 | 14 | 8 | 4.745 | 897 | 13,613 |
| **`Ref11_F66E`** | **`F66E8AA8`** | **2** (`34.61 / 34.64`) | **34.625** | **22.930** | **19.645** | **40.584** | **16** | **11** | **4.975** | **686** (`peak 9,499`) | **6,164** |

- **Notes:** Both warm rides (`14:59:41` and `15:00:47`) kept `camera_off_most = 0.0`, `level = 0`, and exited cleanly with `no_room = 1` once during warmup and `<= 9.4 ms` pipeline waits (`1.6 / 9.4 / 9.3 ms`). `draws_per_frame` averaged `7,571.85` (vs `7,187–7,538` across 8.4 sessions).
- **Conclusion:** Small helper/scratch reuse did not beat the `~34.1–36.1 FPS` 8.4 Reference variance, and seconds `26–31` still spiked (`11/12` seconds `>= 42 ms`). Next step: either capture `BENCH_PROFILE=submit` on `F66E8AA8` to measure exact event drain / copy flush / fence-wait breakdown in seconds `26–31`, or roll back to 8.4 `FE719C73` via `bin\larp.pass84-FE719C73.exe.bak`.

### Diag11_Submit (`LARP_BENCH_PROFILE=submit` on `F66E8AA8`)

| Profile (`4,038` warm frames) | Warm FPS | 1% / 0.1% low | P99 ms | `PrepUs` | `EventMirrors` / `Us` | `MipCopyRecordUs` | `SmallSendUs` | `CopyFlushSignal` / `Wait` | `between lists` (not sent / copy) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| **`Diag11_Submit`** (all warm) | 35.660 | 23.96 / 21.53 | 39.349 | 4,677 | 208.1 / 603.5 | 282.9 (`256` reg) | 1,600.0 | 17.57 / 10.13 | 4.311 ms (`2.389` / `0.907`) |
| **Slow `26–31s` `>=42 ms`** (`11` frames) | — | — | — | 9,677 | 806.4 / 2,391.5 (`10,248` max) | 1,636.8 (`1,490` reg) | 2,273.4 (`21,588` max) | 19.55 / 11.00 | — |

- **Findings:** `EventUnbinds` (`0.42 us`) and `EventRemakes` (`0`) are negligible, and `CopyPlanUs` (`28.99 us`) was already tiny. Almost the entire `EventDrainUs` cost (`608.8 -> 2,400.1 us`) comes from sequential `descriptor::remake(handle, By::Drain)` calls (`208 -> 806`, max `2,500` handles, peaking at `10.25 ms` on one frame), driving `between lists: a submission not yet sent` (`2.389 ms/frame`) and `QueueIdleUs` (`8.22 ms` in `26–31s` slow frames). Meanwhile `DirectBusy` (`7,308 / frame`) forces `15.91` queued `HeapBatches`, `17.57` copy flushes (`100%` from `signal_copies`, `0` from tiles/scatter/rollover), and `10.13` GPU waits (`0.907 ms/frame`). Target for **Pass 12**: reuse existing slot resources (`keep_shown_owned` in `make_from`) and test parallel `drained.mirrors` workers.

## Pass 12 · Diag12_Submit (parallel EventMirrors rejected) · 17 December 2026

**Rejected `LARP_PARALLEL_MIRRORS` fan-out (`50FA747A`). Reverted parallel worker pool (`keep_shown_owned` retained).** Archived in `profiles-7c/Diag12_Submit` (`CARD_TIMES=1; BENCH_PROFILE=submit`, `2` warm rides, `3,948` warm CSV frames, `3,477` GPU frames).

| Profile | Warm FPS | 1% / 0.1% low | P99 ms | `PrepUs` | `EventMirrors` / `Us` (warm) | `EventMirrors` / `Us` (`26–31s >=42 ms`) | `between lists` |
|---|---:|---:|---:|---:|---:|---:|---:|
| **`Diag11_Submit`** (`1` thread) | 35.660 | 23.96 / 21.53 | 39.349 | 4,677 | 208.1 / 603.5 | 806.4 / 2,391.5 (`10,248` max) | 4.311 ms (`2.389` not sent) |
| **`Diag12_Submit`** (`4` threads) | 34.860 | 22.01 / 17.69 | 42.044 | 5,515 | 213.1 / **1,230.7** | 961.9 / **3,988.7** (`14,632` max) | 4.718 ms (`2.791` not sent) |

- **Root cause:** Parallelizing `remake(handle, By::Drain)` across `4` threads doubled `EventMirrorUs` (`603.5 -> 1,230.7 us`, `2.90 -> 5.78 us/call`) due to mutex convoying and cache-line bouncing on `texevents::REGISTRY` / `HELD` and D3D12 `CreateShaderResourceView` device locks, adding `+0.402 ms/frame` to GPU `between lists: a submission not yet sent`. Reverted the worker pool cleanly.

## 8.4 `HEAP_SCATTER=1` (`Ref84_HeapScatter`) · 17 December 2026

**Measured on restored 8.4 (`FE719C73`) without shader rebuild (`NO_MODS=1; DISPLAY_SIZE=1920x1080; HEAP_SCATTER=1`, `HEAP_DIRECT` unset).** Archived in `profiles-7c/Ref84_HeapScatter`. Clean exit, `0.0` camera deviation on warm rides (`17:13:11` `35.81 FPS`, `17:14:17` `35.87 FPS`), max PSO wait `0.6 ms`, `level = 0`, `no_room = 0`.

| Session | Build / Switch | Warm FPS | 1% low | 0.1% low | P99 ms | Slow sec `/112` | `26–31s` slow `/12` | Host `prep_ms` | Peak `card_mb` |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `Final84` (`A`/`S`/`A2`/`S2` mean) | `8.4` (`HEAP_DIRECT=1`) | 35.069 | 23.511 | 20.479 | 39.564 | 13 / 112 | 5.8 / 12 | 4.934 | 9,537 max |
| `Ref10_HD0` (`B1+B2`, offline report) | `8.4` (`HEAP_DIRECT=0`) | 36.425 | 22.410 | 19.638 | 41.536 | — | — | — | — |
| **`Ref84_HeapScatter`** | **`8.4` (`HEAP_SCATTER=1`, `HD=0`)** | **35.840** | **22.405** | **20.825** | **41.700** | **25 / 112** | **10 / 12** | **6.045** | **9,270** (`552` headroom) |

- **Verdict:** Matches the Pass 6B / `Ref10_HD0` trade-off (`+0.77 FPS` average over `Final84` mean and `-267 MiB` lower peak VRAM, at the cost of `-1.1` on 1% low, `+2.1 ms` P99, and `+1.1 ms` CPU `prep_ms`). `HEAP_DIRECT=1` remains the better frame-pacing default (`39.56 ms` P99); real `+2–5 FPS` headroom requires **`larp-shader`** RDNA 2 (`gfx1031`) optimization targeting top shaders (`915ed81ea580a276`, `6d7fe7745ab9c6d8`, `a53a7977fe762268`, `39f0e9aeb156a61c`).

## Pass 10 · Green screen during Diag10_TakeSplit · 17 December 2026

**Failed session. Exclude from performance comparisons.** The main install still hashes to 8.4 `FE719C73`. The isolated `profiles-7c/Diag10_TakeSplit` ran `4637664B84920D1EED34F9ABB52AD0BDCA28411FF27869323FD3D96ACE79D1BB` on the RX 6750 XT, driver 32.0.21045.35002, Windows 26300. Series X, 1920×1080 render, 3840×2160 HDR10 output, 60 FPS target, tearing allowed, VSync off, FG off, `HEAP_DIRECT=1`, `BENCH_PROFILE=1`, frozen `history84slow` and full pipeline waits. No `PIECES_FIRST` override in the archived INI. Eleven other Pass 10 sessions each produced three CSV rows. This one produced one.

| Local time (IST) | Evidence |
|---|---|
| 14:20:22 | Ride 1 saved 2,136 frames, 37.73 FPS, 21.59 / 16.37 lows, 40.109 ms P99. |
| 14:20:29 | Ride 2 camera started. |
| 14:21:01 | Last sampled card usage 9,419 MiB vs 10,123 MiB target at pressure level 0. The pool did refuse some requests. |
| 14:21:05 | Last five seconds reported zero pipeline waits. First device-removed errors `0x887A0005` at 14:21:05.704, about 36 s into the ride. |
| 14:21:37 | Removal report gave `0x887A0006`, GPU page fault `0x44a94f000`, 9 flights (59862–59870), 132 lists. No PSO creation running. |
| 14:22:03 | Windows started again. Kernel-Power 41, bugcheck code 0. Two Windows Error Reporting entries refer to the same `WATCHDOG-20261217-1421.dmp`, [LiveKernelEvent 141](https://learn.microsoft.com/en-us/windows-hardware/drivers/debugger/bug-check-0x141---video-engine-timeout-detected). The two other report filenames date to Dec 14. Count one new timeout. |

**Narrowest defensible location.** DRED index 45 maps to submission 59863, graphics fence 61984, list 13 (zero-based). Progress stopped at 323/331 near `ClearDepthStencilView` after two color clears. Nearby mesh draws use pixel `0f4693d56bb63abc`. Four recently freed objects overlapped the reported address, one 1024² f28 texture, two 256² f78 textures and an RT bottom-level table slab. [DRED limitations](https://learn.microsoft.com/en-us/windows/win32/direct3d12/use-dred) prevent treating that location or any single allocation as the offender. These logs establish a GPU page fault and timeout. They do not establish an HDR issue, VRAM exhaustion, a particular shader, a defective card or a specific use-after-free.

**Disposition.** No retry or deployment. Snapshot in `target/incident-20261217-1421-Diag10_TakeSplit` includes both streams, CSV, INI, system log and hashes. The critical errors are in `play.log.err` (SHA-256 `BF0BB1BB948E1691702B1EE1CD201FB40C0718562203459C72BEFD431FEE226C`). Next audit the resource generation used to build each RTV/DSV against the one pinned on the list, and trace heap/RT slab retirements through the last consumer fence. Check late submissions and deferred translation. Keep the 8.2 shader protections intact.

**Separate source recovery.** After the reboot `host.rs` ended at a literal diff-preview truncation marker (file timestamp 14:22:52, after the 14:18 build). The intact 511,999-byte prefix was preserved. The tail came from local Git blob `e126abf6e84f91fe2f6b0a971259485e7704c17f` at a unique 1,024-byte overlap. The early pieces order experiment and timing blocks were reconstructed from existing metrics, the previous pass notes and release line offsets. The repaired source is not byte-identical to the pre-reboot PDB checksum. The saved diagnostic binary and installed 8.4 were left untouched.

### Offline lifetime audit · 17 December 2026

**Confirmed defect in the deferred recording path.** The incident log at 08:48:28.405 UTC confirms six translator threads. `list/thin.rs` copied the RTV/DSV record bytes for target bindings and both clears. Each copy still contained a raw title resource pointer. The recording already retained buffers and pipelines, but these three calls never retained the objects behind their copied views. A title release before translation could therefore destroy an object before `host_copy` or `HostList::uses` could protect it. The later submission fence cannot protect an object lost before translation.

**Reproduction.** An offline test records two contiguous color targets, one depth target and two separate clears, overwrites the descriptor slots, hands off the words, then releases all five title references while the translator is held back. Before the change, all five objects were destroyed while the chunk was queued (test failed, expected zero). With the change, zero were destroyed while queued and all five were released when the abandoned recording was dropped. The test uses refcounted stand-ins with the real recording and chunk handoff code. The two logs are `before-targets.log` and `after-targets.log` in the incident folder.

**Source changes.** Retain from the same tag-checked descriptor snapshot before publishing the chunk. Both clears now use one owned host copy for the view and the list reference. For draws, a second `same` variable previously discarded host identity and foreign-pass checks. Reuse now requires matching descriptors and identical live host allocations in slot order. The list records the exact allocations bound for drawing. Keep typed null slots, draw calls, shader inputs, resource states, HDR and graphics settings intact. When DRED is enabled, clear markers carry the same `copy=` number as named title textures. Zero denotes a texture outside that numbered set.

**Other paths checked.** A live title resource initializes its host copy once. The evidence did not establish an in-place swap between clear lookups. RT table uploads already retain the slab resource on the list. The submission relay checks device removal before normal retirement, important because [a removed device can report an all-ones fence value](https://learn.microsoft.com/en-us/windows/win32/api/d3d12/nf-d3d12-id3d12fence-getcompletedvalue). Left compaction, RT and queue scheduling unchanged.

**Attribution limit.** The failed run has no marker associating commands 321–323 with a specific texture or its release time. All four freed object names appear only in the post-fault report. The CPU reproduction proves a lifetime violation on the active path. It cannot prove that this particular GPU address came from that violation. No GPU benchmark, gameplay, visual comparison or deployment during this audit.

**Verification.** The same 23 selected CPU tests passed in debug and optimized release builds (555 other tests filtered out). `cargo check` passed for the release launcher and the GPU library with `diagnostics` enabled. Logs are `cpu-lifetime.log`, `cpu-lifetime-release.log`, `release-lifetime.log` and `diagnostics-lifetime.log` in the incident folder. The installed executable remains `FE719C73`.

## Pass 9B

**Scope & validation (`0%` shader rebuild).** Compiled exact identical workspace source in a separate `--target-dir target\znver5` with `RUSTFLAGS="-C target-cpu=znver5"` (`0A390483CF9DC32DAB874525DB94AB2E4F68D3DFEA7B4392FE7942BD8524B324`) against the portable generic release (`F416B9E55E25C84C61FFF2166766B739E3F412B986D4213BDB17C723EF541311`), keeping `cargo test --release --offline --locked` passing across `larp-formats` (`58+1`, `0` failed), `larp-gpu` (`538`, `0` failed, `35` ignored), and `larp-shader` (`219+2+4`, `0` failed, `11` ignored). All 6 launches (`Gen9B_A1`, `Zen5_B1`, `Zen5_B2`, `Gen9B_A2`, `Diag9B_Gen`, `Diag9B_Zen5`) used isolated profile directories under `profiles-7c` with identical frozen `PSO_REPLAY_DIR` (`history84slow`), Series X 1920×1080 TAAU, 60 cap, FG off, HDR on, `HEAP_DIRECT=1`, and exited `0` with `0.0` camera deviation on all 12 warm rides (`0` dropped draws; AMD driver `32.0.21045.35002`).

### Unprofiled Reference A/B/B/A (rides 2–3 means)

| Session | Build | Warm FPS | 1% low | 0.1% low | P99 ms | Slow sec /112 | Host `prep_ms` | Headroom MiB | Refusal deltas |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `Gen9B_A1` | Generic (`F416B9E5`) | 33.430 | 21.855 | 18.570 | 42.707 | 29 | 4.981 | 885 | 3,306 |
| `Zen5_B1` | `znver5` (`0A390483`) | 33.990 | 21.795 | 17.880 | 42.730 | 31 | 5.085 | 900 | 5,426 |
| `Zen5_B2` | `znver5` (`0A390483`) | 33.180 | 21.635 | 17.010 | 42.633 | 29 | 5.210 | 619 (`no_room=5`) | 13,037 |
| `Gen9B_A2` | Generic (`F416B9E5`) | 34.025 | 21.955 | 17.820 | 42.059 | 28 | 5.150 | 863 | 10,124 |
| **Generic mean** | **`A1 + A2`** | **33.728** | **21.905** | **18.195** | **42.383** | **57 / 224** | **5.066** | 863 min | 13,430 |
| **`znver5` mean** | **`B1 + B2`** | **33.585** (`-0.42%`) | **21.715** | **17.445** | **42.682** | **60 / 224** | **5.148** | 619 min | 18,463 |

### Profiled `Diag9B` (`LARP_BENCH_PROFILE=1`, rides 2–3 all warm frames)

| Profile | Warm frames | Warm FPS | P99 ms | `Prep` ms | `TextureStage` ms | `SmallSend` ms | `MipEncode` ms | `QueueIdle` ms | Headroom MiB | Refusal deltas |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `Diag9B_Gen` (`F416B9E5`) | 3,790 | 33.470 | 42.512 | 5.0475 | 2.0524 | 1.7758 | 0.3788 | 3.1274 | 819 | 25,311 |
| `Diag9B_Zen5` (`0A390483`) | 3,897 | 34.415 | 41.807 | 4.7939 | 1.9726 | 1.6617 | 0.3599 | 2.8728 | 890 | 13,634 |

**Decision:** Keep the portable generic build live (`FE719C73`); do **not** promote `znver5`. While `Diag9B_Zen5` ran faster in the single profiled pair (`4.794` vs `5.048 ms` Prep, `0.360` vs `0.379 ms` MipEncode), that difference tracked an `+71 MiB` OS DXGI headroom / `-46%` refusal shift (`890` vs `819 MiB`). Across the 4-session unprofiled A/B/B/A (`12` rides), `znver5` produced zero reproducible win (`33.585` vs `33.728` FPS, `-0.75` on `0.1%` low, `+0.30 ms` P99, `5.148` vs `5.066 ms` `prep_ms`). This aligns with Pass 9A: route throughput and tails are governed by DXGI headroom and copy-queue synchronization rather than scalar/`znver5` CPU codegen. Next targets move to **copy-queue / `SmallSend` / `HEAP_DIRECT` contention** and **9C** (Kelvaroq-inspired adaptive reclamation telemetry for 1440p Play).

## Pass 9A

**Scope & validation.** Verified all `14/14` built-in launcher presets (`tools/test_launcher_presets.ps1`, `25` checks) and [`launcher.ini`](file:///E:/Archives/larp-amd-4.7.3%20-%20Amit/launcher.ini) already enable `hdr = on`. Built `F416B9E55E25C84C61FFF2166766B739E3F412B986D4213BDB17C723EF541311` (`0` shader/pipeline changes; `538` `larp-gpu` tests + `17` Python `tools` tests passing) and ran isolated `Diag9A` (`Route 1 × 3`, `LARP_BENCH_PROFILE=1; LARP_CARD_TIMES=1; NO_MODS=1; HEAP_DIRECT=1`) without altering live `FE719C73`.Note: AMD driver `%LOCALAPPDATA%\AMD\DxcCache` rolled over (`0.0 GB`) before `Diag9A` startup and warmed `~2.1 GB` (`c9675185...parc`) cleanly before completing all 3 runs (`exit 0`). Warm rides 2 & 3 recorded `33.56 / 33.15` profiled FPS (`22.94 / 21.53` 1% low, `21.15 / 16.71` 0.1% low, `41.877 / 42.862 ms` P99; minimum sampled DXGI headroom `831 MiB`, `8,589` total session refusal deltas across `11` windows, `0` pipeline waits).

### `MipEncodeUs` split, byte volumes, and allocator misses

Across `3,777` warm frames (`40` frames `>=42 ms` slow, `3,737` faster):

| Group (warm rides 2–3) | Frames | `frame_ms` | `MipOps` | `CopyRegions` | `Upload+Gpu+Copy MiB` | `DetileRec ms` | `CopyRec ms` | `BarrierRec ms` | `MipEncode ms` | `MipSubmit ms` | `Prep ms` | `SmallSend ms` | `QueueIdle ms` | Misses (pool/scratch/up) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| High traffic (`>=299` ops) | 389 | 34.871 | 484.9 | 1,060.4 | 3.51 + 4.36 + 1.03 = **8.91** | 0.042 | 1.155 | 0.169 | 1.407 | 0.046 | 7.816 | — | 4.470 | 0.52 / 0.35 / 0.00 |
| Slow (`>=42 ms`) | 40 | 44.917 | 556.6 | 1,301.7 | 4.75 + 7.14 + 1.56 = **13.45** | 0.058 | 1.392 | 0.212 | 1.711 | 0.045 | 11.113 | 3.836 | 7.078 | 1.05 / 0.15 / 0.00 |
| Faster (`<42 ms`) | 3,737 | 29.821 | 128.9 | 247.1 | 0.89 + 1.76 + 0.41 = **3.06** | 0.017 | 0.288 | 0.049 | 0.369 | 0.023 | 5.001 | 1.808 | 2.934 | 0.13 / 0.08 / 0.00 |
| **Mix-matched slow (`mix_slow`)** | 27 | **44.759** | 450.0 | 1,084.4 | 3.73 + 5.73 + 1.16 = **10.62** | 0.049 | 1.167 | 0.172 | 1.428 | 0.038 | **10.490** | **4.150** | **7.072** | 1.15 / 0.00 / 0.00 |
| **Mix-matched faster (`mix_faster`)** | 27 | **35.863** | 428.5 | 951.3 | 3.37 + 5.87 + 0.97 = **10.21** | 0.050 | 1.029 | 0.153 | 1.272 | 0.046 | **8.094** | **2.093** | **4.788** | 1.26 / 0.07 / 0.00 |

* **`CopyTextureRegion` dominates `MipEncodeUs`, not detile compute or scratch barriers.** Inside `MipEncodeUs` on slow frames (`1.711 ms`), `MipCopyRecordUs` (`1.392 ms`) accounts for **`81.4%`**, `MipBarrierRecordUs` (`0.212 ms`) **`12.4%`**, and `MipDetileRecordUs` (`0.058 ms`) **`3.4%`**; `MipSubmitUs` (`Close` + queue submit) adds only `0.045 ms`. On the GPU (`LARP_CARD_TIMES`), `"layer: mip handles' copies"` averages only `0.143–0.245 ms/frame`.
* **What actually drives slow frames when mip mix & second match (`+8.90 ms` gap):** `MipEncodeUs` (`+0.156 ms`), `TextureStageUs` (`+0.117 ms`), and allocator misses (`0.00` scratch misses, `1.15` vs `1.26` read-pool misses) do **not** explain the divergence. Instead, `mix_slow` frames spike in **`QueueIdleUs` (`+2.284 ms`)**, **`SmallSendUs` (`+2.057 ms`, `4.150` vs `2.093 ms`)**, `HeapSendUs` (`+0.404 ms`), **`HeapCopyBytes` (`+7.57 MB`, `38.34` vs `30.77 MB`)**, and **`TitleBatches` (`+111.8`, `829.7` vs `717.9`)**.
* **Queue & copy-queue diagnosis (`LARP_CARD_TIMES`):** `between lists` accounts for `3.99–6.54 ms/frame` of GPU idle (`2.03–4.50 ms` `a submission not yet sent`; `0.92–1.15 ms` `behind a wait for the copy queue`), while the copy queue transfers `330–744` fed-heap ranges (`28–32 MB`) + `58–60` object buffers (`19–20 MB`) per frame and puts `10.7–11.1` host submissions behind it (`LARP_HEAP_DIRECT=1` hits only `0.11–0.45%` in place due to `heap busy` `6,090–9,622`). Other heavy GPU work remains `layer: ray-tracing structure builds` (`1.46–2.75 ms/frame`) and compute `191ecaed66eea3b1` (`0.27–1.89 ms/frame`).

Reproduce from workspace root:
```powershell
$d = 'E:\Archives\larp-amd-4.7.3 - Amit\profiles-7c\Diag9A\data\benchmark\profiles'
python tools/mip_bursts.py --scratch --split "$d\2026-12-17_06-57-26.csv" "$d\2026-12-17_06-58-33.csv"
```

## Pass 8.4

### What actually stalled

The historical 75.99 ms hitch in Ref83_B2 contained a 57.4 ms pipeline wait. The old per-key log required 250 ms, so the original PSO cannot be identified retroactively. On 17 Dec UTC the new logs caught similar episodes with exact keys. On Verify84_D2 at 05:13:24.860, frame 10334 (ride 3, 47.86 s), one list thread made `c3219aa7a1a2ba1706b9cdb809683a44` while another waited for it. That mesh `51143b3b48a006c2` / pixel `5a85914b4dbf77fa` state existed in the creation catalog but neither graphics history list. Longest wait was 44.9 ms in a 74.79 ms frame, with 53 ms GPU idle and 5 ms preparing submissions. The thread waits overlap. Verify84_A4 also hit 46 and 49 ms waits on separate frames at 05:20:05.

`Trace84` (C535A739) showed why the existing startup hold can still miss. The layer may warm a disk blob and release the graphics PSO until a real draw needs it. `23f98ff8…` took 8.446 ms to make despite only 0.380 ms in the cached driver call. Its masked version `bd04cd4e…` took 47.872 ms on a worker without a blocking wait. `9d4c8599…` was last drawn in session 98, just outside session 109's 10-session window. A different 64.65 ms hitch on ride 3 had no pipeline wait. Do not attribute every spike to PSOs.

### Selection experiments

Intermediate release `299E8800ABC195149F392C322CA06A3EDD0E9C4603B03C28C27D5CFC8C11332E`. The replay switch froze the graphics, quad and compute lists before Trace84. Each launch used fresh copies of saves and settings in `profiles-7c`. The driver cache was shared. Each row averages rides 2 and 3 of a three-ride session, including the per-ride P99. Both warm camera deviations were zero. The wide policy retained 2,706 keys vs 2,181, including 13 older entries and 512 from historical masked draws. Count hits only when an extra PSO was ready on first demand.

| Traced session | Detile batching | Wide prewarm | FPS | 1% low | 0.1% low | P99 ms | Extra hits |
|---|---|---|---:|---:|---:|---:|---:|
| Ref84_A1 | Off | Off | 35.025 | 23.775 | 21.085 | 39.305 | 0 |
| Ref84_B1 | On | On | 36.155 | 24.060 | 20.235 | 38.031 | 0 |
| Ref84_C | On | Off | 35.745 | 24.025 | 20.705 | 38.860 | 0 |
| Ref84_D | Off | On | 35.165 | 23.965 | 19.225 | 39.157 | 7 |
| Ref84_B2 | On | On | 35.170 | 23.815 | 20.500 | 39.523 | 3 |
| Ref84_A2 | Off | Off | 35.485 | 24.240 | 21.725 | 38.364 | 0 |

`fff5c7b0354768619fa4f8078d0bc324` waited 15.777 ms in A1 and hit in B2. `9f2d1ac5…` and `099ae88c…` waited 11.900 and 9.861 ms in Trace84 and hit in D. Different scenes used different keys. Combined B vs A improved average by 0.408 FPS but lost 1.038 FPS in the 0.1% low, with 28 vs 24 seconds ≥42 ms out of 224. Batching stays off.

| Trace off, batching off | Wide prewarm | FPS | 1% low | 0.1% low | P99 ms | Menu hold ms |
|---|---|---:|---:|---:|---:|---:|
| Verify84_A1 | Off | 35.290 | 23.700 | 20.630 | 39.755 | 6,318 |
| Verify84_D2 | On | 35.335 | 23.475 | 18.575 | 39.382 | 6,510 |
| Verify84_D3 | On | 35.190 | 23.735 | 21.565 | 39.808 | 6,378 |
| Verify84_A4 | Off | 34.615 | 21.575 | 14.185 | 39.836 | 6,388 |

Wide vs off averaged 35.263 vs 34.953 FPS, 23.605 vs 22.638 low 1%, 20.070 vs 17.408 low 0.1%. The last control had several pipeline stalls and strongly influenced these differences. Wide selection still missed `c3219aa7…`. Keep the wider experiment separate from the targeted build.

### Exact slow graphics keys

The normal startup set gets first priority. With `LARP_PSO_PREWARM` unset, up to 128 distinct graphics keys from successful in-play waits ≥8 ms can fill remaining slots under the existing 6,000 cap. Startup reuses known pipeline descriptions. A missing key still takes the original draw and wait path. No shader, sampler, image quality, synchronization or draw policy changes. No rebuild of the shader cache is required.

The background writer updates `cache/pipelines/slow-graphics-pipelines.txt` after new stalls. Only actual draws update recency. Set `LARP_PSO_PREWARM=0` for the old selection or `1` for the wider experiment. Keep `LARP_BATCH_DETILE` unset. For diagnosis enable `LARP_PSO_TRACE=1` and run `python -B tools/pso_waits.py <play.log> [more logs]`. Add `--export <new-file>` for a separate seed list. The analyzer groups overlapping waiters by frame and key within each log. For heavier threads that were already building before first demand, the remaining wait may be all that is visible.

Final release `FE719C73177FC8C875FB45FEB17FAD36CF97DA479AE274FB02F580533B07225A`. All 35 graphics keys exported from the preceding 11 sessions matched the local catalog. `LARP_PSO_REPLAY_DIR` supplied the same frozen session 109 history and seeds to all four final A/B/B/A launches (`Final84_A` → `Final84_S` → `Final84_S2` → `Final84_A2`) and prevented history learning during comparison. Tracing and detile batching were off. In normal play the next session is 110. At inspection 4 of the 35 were already recent, leaving 31 extra candidates including `c3219aa7…`. All four launches exited `0` with `0` crashes, `0` dropped draws, and `0.0` camera deviation across all eight warm rides (`tools/pso_waits.py` updated to strip ANSI escape sequences so `waited for its pipeline in play` records parse cleanly).

| Final A/B/B/A | Prewarm | Ride 1 FPS (excl.) | Warm FPS | 1% low | 0.1% low | P99 ms | Slow sec /112 | Headroom MiB | Refusals | Graphics waits ≥8 ms |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| `Final84_A` | Off | 37.61 | 35.425 | 24.035 | 21.290 | 38.784 | 12 | 637 | 7,261 | 2 in R1 (`10, 31 ms`; `9882d869` in seed) |
| `Final84_S` | Slow keys | 37.54 | 36.060 | 24.395 | 21.580 | 38.141 | 10 | 666 | 3,729 | **0** |
| `Final84_S2` | Slow keys | 37.11 | 34.070 | 22.040 | 16.980 | 40.947 | 18 | 501 | 11,397 | 2 unseen (`8 ms` `b034aa27` R1, `54 ms` `02b211c6` R3) |
| `Final84_A2` | Off | 36.58 | 34.720 | 23.575 | 21.775 | 40.384 | 12 | 616 | 14,376 | 3 (`11, 20 ms` R1; `10 ms` `ff61def8` in warm R3) |

**A/B/B/A verdict & deployment:** Across 4 warm rides per arm, steady-state throughput is parity within OS DXGI headroom variance (`35.065` slow-prewarm vs `35.073` control FPS; `39.544` vs `39.584 ms` P99), while all **35 seeded slow graphics PSOs had zero waits** across all 6 `S`/`S2` rides (eliminating `9882d869` seen in `A`). Unseen keys (`02b211c6` with shared pixel shader `5a85914b4dbf77fa`) cannot be learned under read-only `LARP_PSO_REPLAY_DIR` but now record automatically into `slow-graphics-pipelines.txt` in normal gameplay (`note_slow`, ≤128 keys, `LARP_EXP_INDIRECT_DRAW_BUDGET=on`). Deployed `FE719C73` live to [`E:\Archives\larp-amd-4.7.3 - Amit\bin\larp.exe`](file:///E:/Archives/larp-amd-4.7.3%20-%20Amit/bin/larp.exe) with [`cache\pipelines\slow-graphics-pipelines.txt`](file:///E:/Archives/larp-amd-4.7.3%20-%20Amit/cache/pipelines/slow-graphics-pipelines.txt) (`35` verified keys) seeded and verified `8.2` (`C8BCF7B0`), `7G` (`83768B81`), and `7E.1` (`A9CCE22E`) backups preserved.

## Pass 8.3

**Decision.** Keep batching off by default. Both Reference pairs gained average FPS but lost 0.1% low. Warm average rose 1.22%, mean ride P99 fell by 1.03 ms, and the 0.1% low fell 4.98%. The older 7G controls averaged 35.675 FPS under different conditions. There is no measured win over 7G here.

**Build.** `target\release\larp.exe` SHA-256 `D58E2DAF4AAB96D8A70BDF3849AEF226CA8534F890A8B9D76C2F9BE05AC9E943`. Installed 8.2 remains `C8BCF7B0`. A and B use the same 8.3 executable with `LARP_BATCH_DETILE=0` and `1` respectively. All eight three-ride launches below exited 0, with no logged device removal, errors or reported dropped draws. The first ride in each launch had ~6,617 m camera deviation and is excluded. All 16 subsequent rides recorded zero deviation. Each session used a separate copy of the saves under `profiles-7c`, Series X Reference 1920×1080 TAAU, FG off, 60 cap and Route 1. No changes to Play, user saves or caches by hand.

### Reference without profiling

Means of rides 2 and 3, including the two ride P99s. Times are the end of ride 1 on 17 Dec UTC. Slow seconds contain at least one frame ≥42 ms. Headroom is the minimum sampled OS DXGI budget minus usage. Refusals count logged retries over the entire session.

| Profile | UTC | FPS | 1% low | 0.1% low | P99 ms | Slow seconds /112 | Headroom MiB | Refusals |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| Ref83_A1 | 03:59:44 | 35.195 | 24.300 | 21.670 | 39.144 | 12 | 696 | 5,474 |
| Ref83_B1 | 04:03:37 | 35.515 | 23.845 | 19.985 | 39.218 | 11 | 620 | 12,542 |
| Ref83_B2 | 04:07:30 | 35.730 | 23.980 | 19.700 | 38.510 | 6 | 671 | 7,890 |
| Ref83_A2 | 04:11:48 | 35.190 | 22.945 | 20.095 | 40.644 | 17 | 671 | 7,390 |

Across four warm rides per arm, A → B was 35.1925 → 35.6225 FPS, 23.6225 → 23.9125 low 1%, 20.8825 → 19.8425 low 0.1%, median 28.303 → 27.945 ms and P99 39.894 → 38.864 ms. Slow seconds fell 29 → 17 of 224, and seconds under 30 FPS fell 5 → 0. Preserve all outliers. At 04:08:27.837 UTC (B2 ride 2, second 49.83), the 75.99 ms frame included eight pipeline waits, longest 57.4 ms and 226.7 ms summed across threads, 25 ms GPU idle and 3 ms sending textures. The summed waits overlap. The slowest B1 warm frame was 53.24 ms. The earlier `Ref82_B` 97 ms Present stall did not recur in the hitch logs. Its cause remains open.

### Diagnostic and pressure checks

* `Diag83_82` used the actual 8.2 binary. `Diag83_B` used 8.3 with batching. Both enabled `CARD_TIMES=1` and `BENCH_PROFILE=1`. Using the previous ≥346 mip threshold, 20 of 25 slow frames in 3,883 warm 8.2 frames were high traffic. Under batching 15 of 19 in 3,895 were high traffic. For these high-traffic groups, mean mip encoding stayed 1.609 → 1.610 ms, CPU prep was 8.021 → 7.829 ms and queue idle 6.159 → 4.829 ms. This does not isolate GPU time saved. B recorded 21,045 scratch transitions for 33,067 dispatches vs 99,201 required by the old path for that same work (−78.8%). The 8.2 profile had 31,534 dispatches.
* `Pressure83_B` then `Pressure83_A` applied `CARD_BUDGET_MB=9552` to both isolated launches, matching the earlier application target of 9,253 MiB. This only changes the layer's budget. Actual sampled OS headroom remained 859 / 750 MiB, above `Ref82_B`'s 177 MiB. No adaptive band calls were reported. Under this cap A → B was 35.300 → 35.595 FPS, 22.045 → 23.480 low 1%, 16.765 → 20.545 low 0.1%, 40.771 → 39.873 ms P99 and 21 → 15 slow seconds. Peak pressure 4 → 3, `no_room` 2,030 → 870 and refusals 179,822 → 29,623. A had a 42 ms pipeline wait during its 75.85 ms hitch. One pair cannot establish a repeatable memory benefit. Normal Reference refusals increased in both pairs.
* The [recorder](crates/larp-gpu/src/detile_gpu.rs) uses distinct pinned scratch ranges and immutable input uploads. The [host](crates/larp-gpu/src/host.rs) keeps the original texture-copy order, transitions each participating arena to copy source after dispatches and returns it to common after the last wave. The [D3D12 barrier guidance](https://learn.microsoft.com/en-us/windows/win32/direct3d12/using-resource-barriers-to-synchronize-resource-states-in-direct3d-12) permits independent UAV writes in any order. No shader math, mip selection, RT or sampling settings changed.
* Release build passed. GPU library 534 passed, 34 ignored. The separately selected hardware readback test passed all eight BC cases including three batched writes across two arenas, with every output row checked against CPU data. The strict debug-layer test could not initialize (`0x887A002D`), including after linking the bundled Agility exports. Five analysis tests passed. Full-scene temporal parity and extended gameplay stability are unverified.

Reproduce from the workspace with the preserved profiles. The new counter counts individual scratch state transitions. Older profiles omit it.

```powershell
$p = 'E:\Archives\larp-amd-4.7.3 - Amit\profiles-7c'
foreach ($i in 1,2) { python -B tools\compare_rides.py "$p\Ref83_A$i" "$p\Ref83_B$i" }
python -B tools\compare_rides.py "$p\Pressure83_A" "$p\Pressure83_B"
$d = "$p\Diag83_B\data\benchmark\profiles"
python -B tools\mip_bursts.py --ops 346 --scratch "$d\2026-12-17_03-56-15.csv" "$d\2026-12-17_03-57-21.csv"
```

## Pass 8.2

**Installed 17 Dec IST.** Replaced the faulting 8.1 executable with `C8BCF7B0` and verified the installed hash and both 7G and 8.1 backups. Two independent 8.2 launches completed six rides without a device removal. Keep 7G as the performance baseline. No changes to the user's launcher, saves or picture settings.

### World-entry fault isolation

The 8A optimizer could merge `waveReadLaneFirst` calls even when the emitter required separate reads for AMD pixel programs. That defeated the [existing RX 6000 workaround](crates/larp-shader/src/emit/bitcode.rs#L603) and allowed subsequent handle merging. [8.2](crates/larp-shader/src/emit/bitcode/opt.rs#L1374) respects `keep_first_lane` before deduplication. Other programs retain the optimization. The 8.1 global RT barrier, publication pacing, audio, rendering settings, legacy multiply and discard passes stay in place.

* Offline AMD translation covered 20 programs from the outstanding 8.1 list in submission 9777 plus five controls. Comparing the pre-fix source with individual passes disabled isolated a change in just one of those 20 programs. Pixel shader `4a399c417a239bc8` had three lane reads and three heap handles with reuse enabled. Protecting the reads restored 13 of each, with both discards intact. The four changed samples including controls matched the isolated no-lane-reuse DXIL byte for byte. All 25 patched binaries disassembled.
* This establishes a compiler defect. DRED records progress, so neither the op 31 breadcrumb nor offline DXIL proves the exact GPU instruction or descriptor that faulted. No runtime capture matched a faulting GPU address to that pixel shader. The two historical faults are documented [below](#pass-81-recheck).
* Regression tests require three protected reads and handles versus two ordinary ones. Shader tests passed (219 unit, 2 and 4 additional, 11 ignored), GPU library tests passed (534, 34 ignored), and the release build succeeded. The [diagnostic switches](crates/larp-shader/src/lib.rs#L81) now require `1` and participate in both cache identities. A cold rebuild is possible. No manual cache wipe.

### Reference validation

Profiles under `profiles-7c` used separate save copies, Series X, 1920×1080 TAAU, FG off, 60 cap, Route 1. Control SHA-256 `83768B8102E65A167828B59D37BBBA4038098FA58DF8ECD3162ED856AE405F69`. Candidate SHA-256 `C8BCF7B0BAC56D379CFDB1505519D3430B869893B353C46F903747B4942079DC`. Use the mean of rides 2 and 3 for each metric, including per-ride P99. Timestamps in the CSV are UTC.

Two preliminary 8.2 launches produced no complete rides. `Ref82_A` hit `0x8007000E` after cold pipeline preparation. `Ref82_Awarm` reached the route and failed a 262,144-byte allocation with the last system commit sample at 43.0/44.1 GB. These failures had a different signature from the earlier GPU page faults. C had only 3.2 GiB free for an automatically managed pagefile. Existing ignored Rust debug incremental files were compressed in place before retrying. No graphics, OS or pagefile settings changed.

### Completed Route 1 sessions

All four sessions exited 0, with zero logged errors and zero reported draw drops. The first ride in every session reported ~6,617 m maximum camera deviation. All eight warm rides reported zero. The first control preceded the C drive space recovery. The last two sessions ran without mid-ride log polling. These differences, pipeline waits and the variable DXGI budget limit causal comparisons.

| Profile, 16 Dec UTC | Ride 1 FPS, excluded | Ride 2 FPS | Ride 3 FPS | Warm FPS | 1% low | 0.1% low | P99 ms | Seconds ≥42 ms /112 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `Control82_7G` 19:29 | 37.23 | 35.59 | 35.63 | 35.610 | 22.540 | 18.015 | 39.830 | 17 |
| `Ref82_B` 19:58 | 36.52 | 33.32 | 32.90 | 33.110 | 18.610 | 13.985 | 45.624 | 40 |
| `Ref82_C` 20:03 | 36.98 | 36.00 | 35.64 | 35.820 | 23.595 | 19.500 | 38.985 | 14 |
| `Control82_7G_2` 20:07 | 38.29 | 36.03 | 35.45 | 35.740 | 23.960 | 21.605 | 39.421 | 12 |

| 8.2 ride UTC | Frames | FPS | 1% low | 0.1% low | Median ms | P99 ms |
|---|---:|---:|---:|---:|---:|---:|
| B 19:58:45 | 2070 | 36.52 | 18.45 | 12.38 | 27.078 | 44.897 |
| B 19:59:51 | 1886 | 33.32 | 20.50 | 18.25 | 29.607 | 45.392 |
| B 20:00:57 | 1868 | 32.90 | 16.72 | 9.72 | 29.843 | 45.856 |
| C 20:03:21 | 2094 | 36.98 | 19.25 | 13.05 | 26.720 | 42.466 |
| C 20:04:27 | 2038 | 36.00 | 23.69 | 20.49 | 27.548 | 38.740 |
| C 20:05:33 | 2018 | 35.64 | 23.50 | 18.51 | 28.027 | 39.230 |

**All four warm rides per build.** 8.2 averaged 34.465 vs 35.675 FPS (−3.39%), 21.103 vs 23.250 low 1%, 16.743 vs 19.810 low 0.1%, and 42.305 vs 39.625 ms mean P99. 54/224 vs 29/224 seconds had a frame ≥42 ms. The last pair was close in average FPS (+0.08 for 8.2), but the 0.1% low still trailed by 2.105 FPS. Historical `Ref7G` scored 36.010 FPS, 23.915 / 21.305 lows and 39.076 ms P99. Prefer the fresh controls for matching settings.

**Where the runs diverged.** In session order, [compare_rides.py](tools/compare_rides.py) measured minimum DXGI headroom of 278 / 177 / 268 / 255 MiB, peak card usage of 9,226 / 9,221 / 9,252 / 9,126 MiB, and 16,807 / 53,465 / 20,578 / 23,729 streaming refusals. All sessions logged pipeline waits. B had 379 peak `no_room` vs C's 29, 5.895 vs 5.110 ms mean CPU preparation per frame, and 12 vs zero seconds below 30 FPS. B ride 3's 124.6 ms frame included 97 ms in Present. These observations warrant profiling at low headroom. They do not establish that pressure or a specific shader caused the slowdown.

**Remaining checks.** Match free-roam images and temporal behavior for reflections, rain, wet surfaces, shadows and windows. Benchmark metrics alone cannot certify pixel parity or long-session stability. Preserve the protected reads and global RT barrier during future experiments.

## Pass 8.1 recheck

The latest `logs/play.log` and `data/7952987A/crashes.log` show repeated device removal at world entry on Series X, 1920×1080 TAAU, 60 cap, three rides requested, DRED and deferred lists on. The last completed CSV row is still the 15:53:30 UTC Ref7I ride. Neither failed session supplies a performance result. Group the repeated errors from multiple threads by launch.

| 16 Dec UTC | Build attribution | Fault VA | Last reported partial list | Seconds in world |
|---|---|---|---|---:|
| 17:11:35 | 8 (`DC56A0B3`), previous run notes | `0x196e22000` | 606/7000, op 31 | 7 |
| 17:35:56 | 8.1 (`0A51A761`), installed image and deployment timeline | `0x1f0815000` | 724/7049, op 31 | 9 |

The crash file labels both builds `2509e42-dirty`. At the time of the 8.1 recheck the installed executable, local release and 8.1 backup matched SHA-256 `0A51A761B3743AD0650CD0F5FC9D6973453F0F9F7BD4481893DA3C3404FCB286`. The last run exited `-2005270523` (`0x887A0005`), reason `0x887A0006`, with submissions 9777 and 9778 outstanding. A prior distinct fault at `0x1d6447000` also had an op 31 breadcrumb. Its binary attribution is unverified.

**Evidence before 8.2.** Op 31 is an acceleration structure build. [Microsoft's DRED guidance](https://learn.microsoft.com/en-us/windows/win32/direct3d12/use-dred) explains why a progress counter can be displaced from the failing command. The recurrence after reverting `give_sizes` rules out treating that revert as a complete fix. The trace does not establish that a specific list 1 shader, compaction, RAM speed or VRAM exhaustion caused the fault.

**Diagnostic pitfall fixed in 8.2.** Before the fix, source-level overrides `LARP_OPT_NO_MUL`, `LARP_OPT_NO_DISC` and `LARP_OPT_NO_RLF` were independent of the shader optimization mask. The [shader key](crates/larp-gpu/src/shader_cache.rs#L136) and [pipeline manifest](crates/larp-gpu/src/pipeline/manifest.rs#L547) now include them through `SWITCHES`. Support for those overrides in the historical 8.1 executable was never verified.

**Performance investigation.** The [full-route reanalysis](pass8-review.md#local-evidence) covers 3,965 warm 7G diagnostic frames. On ride 3 the high-traffic group defined using ride 2 contained 18/20 slow frames. Check the [experiment order](todo.md) before promoting changes.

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

## Pass #7A — 2026-12-15 — Route 1 measured, 17:36–17:38 UTC

**Hypothesis.** Reduce CPU work and redundant source transitions during large mip bursts in seconds 26–31. Reuse an existing combined read state only when it includes copy-source access. Keep write transitions, conflict boundaries and final states. Reuse detile pipeline bindings on the same list, refresh each dispatch's inputs and retain scratch arenas through retirement. No changes to shader output settings, mip selection, scheduling or frame caps.

**Validation.** GPU, HLE and shader library tests passed (1,006 passed, 48 ignored). The separate D3D12 readback test passed all eight BC cases without the debug layer. The strict test could not start because the layer was unavailable (`0x887A002D`). All 20 sampled shaders produced pipelines and matched the prior DXIL byte for byte. Gameplay visual parity remains unverified.

**Deployment.** Replaced only `bin\larp.exe` (SHA-256 `BECB05CEE09D176F11DA2F217939ED3ABFB60A24988A97E7E4ED121EAFF51DBD`). Saved 6E as `bin\larp.pass6E-32690A59.exe.bak`. Preserved the previous session and launcher files in `target/pass6e-gameplay-20261215-1611/`. The session used Series S with FSR Quality. The saved settings are already back on Series X with native 1080p, 60 cap and direct uploads.

**Measured.** Series X native 1080p TAAU, 60 cap, HEAP_DIRECT=1, FG and profiling off. The inactive upscaler mode was saved explicitly as performance. Launch exited 0. All rides reported zero maximum camera offset. Use rides 2–3 for comparison because the 6E first ride had a camera discrepancy. Archived results, curves, settings and logs in `target/pass7a-20261215-173848/`.

| Finish UTC | Seconds | Frames | Avg FPS | 1% low | 0.1% low | Median ms | P99 ms | Worst frame (curve second) |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| 17:36:38 | 56.6 | 2,085 | 36.82 | 25.55 | 22.65 | 27.170 | 37.104 | 45.40 ms at 30 s |
| 17:37:43 | 56.6 | 2,038 | 36.00 | 24.44 | 22.47 | 27.783 | 38.858 | 45.48 ms at 32 s |
| 17:38:48 | 56.6 | 2,053 | 36.26 | 24.73 | 21.24 | 27.547 | 37.726 | 49.80 ms at 28 s |
| Three-run mean | | | **36.36** | **24.91** | **22.12** | | **37.896** | |

| Warm means | Avg FPS | 1% low | 0.1% low | P99 ms | Seconds with ≥42 ms maximum | Of those, seconds 26–31 |
|---|---:|---:|---:|---:|---:|---:|
| 6E | 35.77 | 23.640 | 20.790 | 39.1555 | 14/112 | 7/12 |
| 7A | 36.13 | 24.585 | 21.855 | 38.2920 | 7/112 | 4/12 |
| Change | +1.01% | +4.00% | +5.12% | −2.21% | −7 | −3 |

**Decision.** Retain 7A as the control. Warm complete seconds reaching 50 ms dropped from one to zero, though second 28 still reached 49.8 ms. This small sample supports a pacing improvement. Without per-frame profiles it cannot isolate which change helped. A 10.6 ms unlimited pipeline wait was reported late in ride 3. All 14 memory summaries reported zero pressure, refusals and no-room events. Sampled card peak was 9,389 MB against a 9,996 MB budget. Free space inside layer heaps peaked at 1,140 MB. These short runs do not cover the reported extended gameplay above 10 GB.

For a separate profiled repeat, `BENCH_PROFILE=heap` adds source reuse, transition, texture and detile counts. List opening is included in resolution and encoding is included in recording. Do not sum those nested times.

## Pass #7B — 2026-12-15 — Route 1 measured, 18:03–18:06 UTC

**Build.** SHA-256 `5521DB6D8F544715909873ABE56BA9CA7893350E6CA69E00053DF8377D97DF69`. Backed up the previous executable as `bin\larp.pass7A-BECB05CE.exe.bak` and both launcher scripts and the standalone S 1440p launcher preset as adjacent `.pass7A.bak` files. The [custom launcher patch](patches/amd-4.7.3-custom-launcher-7b.patch) records the changes outside this checkout.

**Scope.** Integrated the [amd-4.7.4 source changes](https://github.com/iceboerg00/larp-amd/compare/amd-4.7.3...amd-4.7.4) over 7A. Added synchronized presentation for gameplay presets, a single managed streaming budget writer, separate sparse geometry slabs, bounded pending card heap releases, a headroom-sensitive unused mip cache and DXGI high-water logging. This is a combined change. A new result cannot isolate one component.

**Checks.** 1,077 library tests passed, 54 ignored. Separate D3D12 readback passed without the debug layer. All 27 sample shaders validated and produced pipelines on both executables. Only the seven retired ray replacements changed DXIL. Old files remain in the installation for rollback and are ignored by 7B.

**Cache.** Ran 7B preparation twice on the installed game's `shaders.rpf` with six workers and Wave64. First pass translated 25,689 of 25,889. Second pass reused all 25,689 and translated zero. Both skipped 200, with no per-shader reasons in the preparation output. The archive warm-up did not prebuild the full PSO set. First-use pipeline work may still occur. No cache wipe.

**Setup.** Verified the installed executable hash. All six 7A/7B saved settings sections match, as do the launch logs, system reports and launcher/options INIs. Series X, native 1080p TAAU, 60 cap, FG off, direct uploads on, profiling off. 7B logged `vsync_requested=false` and `tearing=true`. No gameplay budget override was active. Exit 0, no logged errors. Archived the inputs in `target/pass7b-20261215-180612/`.

| Finish UTC | Seconds | Frames | Avg FPS | 1% low | 0.1% low | Median ms | P99 ms | Worst frame (curve second) |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| 18:03:59 | 56.6 | 2,117 | 37.39 | 21.33 | 15.90 | 26.772 | 40.660 | 74.54 ms at 1 s |
| 18:05:05 | 56.6 | 1,966 | 34.72 | 23.31 | 19.98 | 28.598 | 39.699 | 52.92 ms at 27 s |
| 18:06:12 | 56.6 | 1,940 | 34.27 | 23.51 | 20.52 | 28.909 | 40.362 | 49.81 ms at 28 s |
| Three-run mean | | | **35.46** | **22.72** | **18.80** | **28.093** | **40.240** | |

**Comparison.** Ride 1 started at zero offset but recorded `camera_off_most=6616.77` and several pipeline waits. All 7A rides and 7B rides 2–3 had zero maximum offset. Compare the arithmetic means of rides 2–3 on each build, including the mean of the per-ride P99s.

| Warm metric | 7A | 7B | Change |
|---|---:|---:|---:|
| Average FPS | 36.130 | 34.495 | −4.53% |
| 1% low FPS | 24.585 | 23.410 | −4.78% |
| 0.1% low FPS | 21.855 | 20.250 | −7.34% |
| Median frame time | 27.665 ms | 28.7535 ms | +3.93% |
| P99 frame time | 38.292 ms | 40.0305 ms | +4.54% |
| Complete seconds with a ≥42 ms maximum | 7/112 | 15/112 | +8 |
| Same threshold in seconds 26–31 | 4/12 | 7/12 | +3 |
| Complete seconds with a ≥50 ms maximum | 0/112 | 1/112 | +1 |

**Where time went.** Averaging the two warm curves at each complete second, 7B was slower in 48 of 56 seconds, including all six in the 26–31 s window. Outside that window the mean of the plotted FPS values still fell from 36.51 to 34.85. All 22 pipeline summaries logged during the 7B warm rides reported zero waits, versus one 10.6 ms wait on 7A. For the 20 host timing summaries per build ending more than seven seconds into the warm rides and before their end, preparation averaged 4.745 → 4.925 ms, draws/frame 7,272 → 7,458 and time with GPU work queued 90.6% → 87.25%. Queue coverage is not GPU utilization. These aggregate samples cannot isolate the cause of the regression.

**Memory.** All 11 periodic summaries showed zero pressure, refusals, pending heap release MiB and no-room events. The largest periodic card sample rose from 9,389 to 9,501 MiB. The new 7B high-water counter reached 9,605 MiB by the last summary. 7A lacked this counter. Peak sampled unused mip cache fell from 462 to 373 MiB. No 10 GiB crossing was logged. This test does not exercise the gameplay VSync or 10 GiB overrides, or establish long-session memory recovery.

**Decision.** Keep 7A as the performance reference. Leave 7B installed for the separate [gameplay check](pass7-review.md). Repeat the matched baseline before attributing the slowdown to a particular change. If it persists, profile both builds on the same route and compare GPU timings and CPU submission gaps before reverting individual changes.

## Pass #7C — 2026-12-15/16 — RX 6750 XT profiling and launcher

**Method.** Isolated copies under the installation's `profiles-7c` folder, common GPU cache, separate logs and saves. Series X, 1080p TAAU, 60 cap, HDR, no FG, direct heap, Route 1. R0 onward used the same built-in input replay to enter the world. Only the separate Native test uses the play cap, VSync and the soft memory budget. Times below are UTC. Use warm rides after checking the camera. The older launcher counted the header of a new results.csv and ended after two rides when asked for three. The 7C script counts data records. R0 and R1 both completed all three rides from an empty folder.

### GPU and host profiling, 15 December

`CARD_TIMES=1`, `BENCH_PROFILE=heap`, `LOG=info`. A and B2 produced two rides each. B lacked the INFO reports and was excluded. Only ride 2 from each build is warm. Both logged zero maximum camera offset on that ride. Use these timings for diagnosis only.

| Metric | A, 7A at 18:20:24 | B2, 7B at 18:24:49 |
|---|---:|---:|
| FPS / 1% / 0.1% | 33.99 / 22.33 / 20.32 | 34.87 / 22.79 / 19.81 |
| P99 | 41.995 ms | 41.000 ms |
| GPU frames in 10 complete windows / ride frames | 1,705 / 1,924 | 1,746 / 1,974 |
| Graphics queue zones | 25.881 ms | 23.989 ms |
| Between lists | 3.843 ms | 5.052 ms |
| Of which, submission not yet sent | 1.756 ms | 3.076 ms |
| Waiting behind copy queue | 0.842 ms | 0.975 ms |
| RT structure builds | 2.087 ms | 1.970 ms |
| Compute `191ecaed66eea3b1` | 1.389 ms | 1.427 ms |
| Host queue idle, all frames / slowest 20 | 1.406 / 5.626 ms | 2.510 / 9.530 ms |
| Host preparation, all frames / slowest 20 | 5.249 / 10.671 ms | 5.088 / 13.745 ms |
| Mip send, all frames / slowest 20 | 0.901 / 3.195 ms | 0.739 / 3.796 ms |
| Mip operations, all frames / slowest 20 | 149 / 533 | 137 / 750 |

The largest measured increase was **waiting for a submission to be sent**. All 20 slowest 7B frames fell in seconds 24–44. Their mean mip encoding time was 2.451 ms and their pipeline wait was zero. Frame preparation, queue idle and substeps overlap. This identifies where time accumulates during hitches. The profiled FPS order reversed, so this pair cannot establish the cause of the unprofiled regression.

None of the seven retired RT hashes was present in every top-40 window on both builds. For example, `b58eb3ca6ee46427` appeared in 9/10 and 10/10 windows respectively. Missing rows have unknown costs. No evidence warrants restoring the old replacements. Copy work is not directly timestamped.

### Unprofiled controls, 16 December

| Session | Finish UTC | Frames | FPS | 1% | 0.1% | P99 ms |
|---|---|---:|---:|---:|---:|---:|
| R0 above normal | 03:39:47 | 2,186 | 38.60 | 22.36 | 16.82 | 39.262 |
| R0 | 03:40:53 | 1,949 | 34.42 | 24.05 | 21.38 | 39.179 |
| R0 | 03:41:58 | 1,960 | 34.61 | 23.66 | 20.63 | 39.517 |
| R1 normal priority | 03:44:12 | 2,086 | 36.80 | 15.40 | 10.97 | 52.595 |
| R1 | 03:45:18 | 1,997 | 35.27 | 16.91 | 14.64 | 55.001 |
| R1 | 03:46:24 | 1,942 | 34.30 | 15.17 | 12.23 | 58.191 |
| R2 deferred lists off | 03:51:58 | 1,758 | 31.05 | 17.47 | 15.31 | 51.863 |
| R2 | 03:53:04 | 1,747 | 30.86 | 22.33 | 19.32 | 42.442 |
| R2 | 03:54:10 | 1,740 | 30.74 | 22.38 | 20.89 | 42.822 |
| R3 two audio workers | 03:55:59 | 2,079 | 36.66 | 17.80 | 10.16 | 43.454 |
| R3 | 03:57:04 | 2,027 | 35.81 | 24.37 | 22.05 | 38.791 |
| R3 | 03:58:11 | 1,946 | 34.37 | 23.25 | 21.48 | 41.397 |

R0, R1 and R3 first rides recorded a 6.6 km maximum camera error. R2's first ride was off by 21.46 m. Rides 2–3 had zero. R0 reproduced the earlier 7B average within 0.02 FPS. R0 was slower than original 7A in 47/56 complete seconds. Its warm 34.515 FPS, 23.855 / 21.005 lows and 39.348 ms P99 remain below the 7A target. The time with work queued averaged 92.7% across 21 complete windows, higher than the earlier 7B session. This argues against explaining the whole loss with queue coverage alone.

R1 changed only `THIN_PRIORITY=normal`. The log confirmed six translators and four decoder workers. Warm FPS was 34.785, lows 16.04 / 13.435, P99 56.596 ms. Complete ride-seconds with a frame ≥42 ms rose from 16/112 to 95/112. Reject normal priority. Both sessions had zero pressure, refusals and no-room events.

R2 tested the [RX 6750 XT streaming workaround](https://github.com/iceboerg00/larp-amd/issues/1378). The deferred-list startup line and switch were both absent. Warm 30.80 FPS, 22.355 / 20.105 lows and 42.632 ms P99. All 56 seconds were slower than R0. Work queued fell to 80%. Keep deferred lists enabled for general play. The separate S Streaming preset is a diagnostic alternative for missing assets. The 10.8% average loss was measured on the X baseline, not on S.

R3 kept offload enabled with two APU workers. Warm 35.09 FPS, 23.81 / 21.765 lows and 40.094 ms P99. The 0.575 FPS gain over R0 came with a 0.746 ms P99 cost and a 1.44 FPS difference between warm rides. Retain four workers.

### Streaming pressure reproduced on R2

At 03:52:20.018 UTC, the pool held 3,631/3,632 MiB. The periodic sample had 530 refusals with card usage at 9,432 MiB and a 9,971 MiB target. The next two pressure changes logged 2,318 and 466 refusals with `card_over=false`. Level 2 was reached in 0.35 seconds. Current usage stayed below the 10 GiB mark throughout this session's samples, with a 9,773 MiB high-water reading. The pool can run out of space independently of card pressure. This establishes a path to reduced distant texture detail. It does not establish a leak.

**7C pager change.** The managed fast path previously needed 544 MiB of headroom to grow. At the rounded sample values only 539 MiB remained. When there is a budget refusal and a full step cannot fit, allow the remaining space after the 512 MiB reserve and any unused pool space, rounded down to 64 KiB. The sample test grants 26 MiB once, then zero if usage stays unchanged. The normal step, hard ceiling, pause behavior, over-target shrink and texture selection are unchanged. The logs count all refusals while the growth decision uses only budget refusals, so this calculation illustrates eligibility rather than proving the exact grant on that frame.

### R4 release check, 16 December

SHA-256 `03FA8719CD8338EE0DBA74E9ACC442C41C7013BBAC531BBAA7D36D5FED6802BE`. Same saved switches and picture settings as R0. All seven retired RT compute replacements were skipped. The four Opus workers and six above-normal list translators remained enabled. The audio output warning followed the window-close event. No audio listening test was performed.

| Finish UTC | Frames | FPS | 1% | 0.1% | Median ms | P99 ms |
|---|---:|---:|---:|---:|---:|---:|
| 04:03:33 | 2,063 | 36.43 | 19.79 | 13.47 | 27.226 | 41.401 |
| 04:04:38 | 2,014 | 35.58 | 22.38 | 19.42 | 27.672 | 40.527 |
| 04:05:44 | 1,996 | 35.26 | 23.31 | 19.67 | 28.320 | 40.531 |

The first ride again had a 6.6 km camera discrepancy. Both warm rides had zero. Compared with R0, warm FPS rose **34.515 → 35.42 (+2.62%)**, median time fell **28.927 → 27.996 ms**, and the number of ride-seconds with at least one frame ≥42 ms fell from 16 to 14 of 112. However, 1% and 0.1% lows fell to **22.845 / 19.545** and P99 increased to **40.529 ms**. R4 was slower than 7A in 41/56 complete seconds, with a 0.71 FPS gap to its average. **Recovery is incomplete.**

Peak card usage reached 9,673 MiB. No pressure change, refusal or no-room event was logged on R4. That does not prove the partial step was taken or caused the difference. R0 also showed zero pressure. The pressure case was reproduced only in the separate deferred-off experiment.

**Validation.** Four Rust library suites passed (1,078 passed, 54 ignored) after fixing a shared heap test that allocated outside the test mutex. The four audio heap tests then passed 30 parallel repetitions. Four comparison-tool tests passed. The launcher scripts parsed, all eight presets passed selection and setting checks, and the installed Presets page rendered with Reference active.

### X Clarity gameplay preset, 16 December

Two 7B Route 1 rides with full textures, native TAAU and a 30 FPS cap. The 3840×2160 swap chain logged `vsync_requested=true` and `tearing=false`. Audio decoding stayed on with four workers. The requested 10,240 MiB budget produced a 9,920 MiB target. Session high-water usage reached 9,605 MiB, with zero pressure, refusals and no-room events.

| Finish UTC | Camera error | Frames | FPS | 1% | 0.1% | P99 ms |
|---|---:|---:|---:|---:|---:|---:|
| 03:48:38 | 18.60 m | 1,668 | 29.97 | 22.60 | 16.72 | 39.158 |
| 03:49:45 | 0 m | 1,675 | 29.98 | 25.30 | 23.39 | 37.180 |

The warm ride's longest frame was 42.78 ms. This verifies the presentation configuration and a short ride. It cannot certify reflections in motion, tear-free cutscenes, audio quality or long-session memory behavior. See [7C analysis and preset guide](pass7-review.md).

### 7C X Clarity (`Play7C`) and 7A vs 7B/7C controls (`R5`–`R7`), 16 December

7C `Play7C` (`X Clarity`, 30-cap VSync, `04:08:10–04:09:17`): Run 1 hit a 739 ms first-use pipeline wait (`29.63` avg, `12.06` / `2.53` lows); warm Run 2 hit **`30.00` FPS** (`24.79` 1% low, `19.81` 0.1% low, `33.340 ms` median, `37.735 ms` P99).

To isolate why `7B/7C` trailed December 15's `7A` (`36.13`), three matched 3-run `Route 1` controls ran inside [profiles-7c](file:///E:/Archives/larp-amd-4.7.3%20-%20Amit/profiles-7c):

| Session | Config / Binary | Warm Avg | 1% Low | 0.1% Low | Median ms | P99 ms | `>=42 ms` (`26–31 s` / all `112 s`) |
|---|---|---:|---:|---:|---:|---:|---|
| **`R4`** | 7C default (`03FA8719`) | 35.420 | 22.845 | 19.545 | 27.996 | 40.529 | 7/12 / 14/112 |
| **`R5`** | 7C + `AUDIO_MMCSS=0; AUDIO_OFFLOAD=0; XMA_THREADS=1; XMA_PRIORITY=1` | 35.300 | **23.800** | **21.390** | 28.102 | **39.790** | **4/12** / **12/112** |
| **`R6_7A`** | Exact 7A binary (`BECB05CE`) inside `profiles-7c` *(Run 2 had 105 ms waits; Run 3 warm 36.45 / 23.58 / 20.00)* | 35.345 | 21.700 | 16.800 | 28.071 | 41.139 | 9/12 / 23/112 |
| **`R7`** | `R5` + `EXP_WINDOW_CULL_ORDER=0; KEPT_MIPS_MB=420` *(observed `level=4`, `refused=1,366`, `no_room=3`)* | 35.535 | 23.885 | 21.335 | 27.979 | 39.480 | 3/12 / 11/112 |

* R6_7A averaged 35.345 FPS across rides 2–3. Ride 2 had 105 ms of pipeline waits, and the clean third ride reached 36.45. These data cannot resolve the small average difference against R4.
* R5 improved both lows and reduced the 26–31 s hitch count. It changed MMCSS, offload, XMA threads and priority together. Preemption is a hypothesis. R7 also changed two variables together and encountered pressure. Keep the dynamic mip limit and WindowCull ordering for now.

## Pass #7D — 2026-12-16 (`0%` Cache Rebuild: `<=12T` Audio Scheduling Fix)

**Deployed binary:** `E:\Archives\larp-amd-4.7.3 - Amit\bin\larp.exe` (`SHA-256: A7CA38775DAD8336C0B519C9D64B2A443F050D84F5D77B5AAA7AB7A7707D2A7B`; rollback backups kept: `bin\larp.pass7C-03FA8719.exe.bak`, `bin\larp.pass7B-5521DB6D.exe.bak`, `bin\larp.pass7A-BECB05CE.exe.bak`).

* **Changes ([audio.rs](file:///c:/Users/amitk/Downloads/larp-amd-main/crates/larp-hle/src/modules/audio.rs), [apu.rs](file:///c:/Users/amitk/Downloads/larp-amd-main/crates/larp-hle/src/modules/apu.rs), [dsp.rs](file:///c:/Users/amitk/Downloads/larp-amd-main/crates/larp-hle/src/modules/dsp.rs)):**
  * Keeps `AUDIO_OFFLOAD=1` enabled (driving audio decoded off the mixer thread), while setting `LARP_AUDIO_MMCSS` default to **`MixerOnly`** on `<=12` logical CPUs (`title mixer` keeps Pro Audio MMCSS; background APU/XMA/DSP workers stay out of real-time MMCSS).
  * On `<=12` logical CPUs, scales default decoder pools to **`2` APU Opus workers** and **`2` XMA workers at `priority=1` (`ABOVE_NORMAL`)** instead of `4` + `3` at `HIGHEST (+2)`.
* **Verification (post-final edit):** `larp-gpu` **`523 passed; 0 failed; 33 ignored`**, `larp-hle` **`283 passed; 0 failed; 5 ignored`**, `larp-shader` **`216 passed; 0 failed; 11 ignored`** (`1,022 passed; 0 failed`), and `17/17` shaders + D3D12 PSOs built (`2` replaced, `0` refused).
* **Route 1 (`R8_7D`, 16 Dec `05:09–05:12 UTC`):**
  * Ride 1 (`05:09:56`, `56.6 s`, `2,185` f): **`38.61`** avg (`22.44` 1% low, `17.83` 0.1% low, `25.788 ms` med, `38.176 ms` P99).
  * Ride 2 (`05:11:02`, warm, `system_budget=9,831–9,870`, `level=0`): **`35.42`** avg (**`23.66`** 1% low, **`21.56`** 0.1% low, `28.208 ms` med, **`39.692 ms`** P99).
  * Ride 3 (`05:12:08`, warm, `system_budget=9,835–9,839`, triggered `level=1→2`, `no_room=18`, `moved=114 MB`): **`35.76`** avg (`22.03` 1% low, `18.04` 0.1% low, `27.520 ms` med, `41.647 ms` P99).
  * **Warm mean (`R8_7D`):** **`35.59` FPS** (`+0.17` vs `7C` `R4`, `+0.25` vs `R6_7A`; faster in `40/56` common seconds vs `R4` and `35/56` vs `R6_7A`), `22.845 / 19.800` lows, `27.864 ms` median (`23.66 / 21.56 / 39.692 ms` on pressure-free Run 2).

**Recheck of the two warm rides.** R8_7D matched R4's 1% low at 22.845 FPS. Its 0.1% low rose by 0.255 FPS, while mean P99 rose from 40.529 to 40.669 ms. Seconds with a frame ≥42 ms increased from 14 to 18 of 112, including 7 to 8 of 12 in the 26–31 s window. Ride 3 encountered pressure. The 0.17 FPS average gain alone does not establish a scheduling fix.

### 7D X Clarity gameplay crash · 16 December 2026, 05:20:16 UTC (10:50:16 IST)

**Outcome** — The RX 6750 XT stopped responding after 236 s in the process and 145 s in the world. The launcher returned `-2005270523` (`0x887A0005`, device removed). The driver reported `0x887A0006` (device hung). [DXGI error definitions](https://learn.microsoft.com/en-us/windows/win32/direct3ddxgi/dxgi-error).

| Evidence | Recorded value |
|---|---|
| Build | Pass 7D, `2509e42-dirty`, SHA-256 `A7CA38775DAD8336C0B519C9D64B2A443F050D84F5D77B5AAA7AB7A7707D2A7B`. Installed EXE, release output and R8_7D matched before rebuilding. |
| Hardware | Ryzen 5 9600X, RX 6750 XT 12,242 MiB, driver `32.0.21045.29003` |
| Gameplay | X Clarity, Series X, 1920×1080 game TAAU, 30 cap, borderless, HDR and Anti-Lag 2 on, FG and sharpening off, medium GI, motion blur / DoF / vignette off |
| Presentation | 3840×2160 swap chain, 3 buffers, `vsync_requested=true`, `tearing=false` |
| Options | `NO_MODS=1`, `DISPLAY_SIZE=1920x1080`, `HEAP_DIRECT=1`, `VSYNC=1`, `CARD_BUDGET_MB=10240`, `D3D12_DRED=1`, `DEFER_LISTS=1`, full pipeline wait, default waves and heap nonuniform list |
| Audio | Mixer registered for Pro Audio, two Opus workers, XMA pool size 2 at priority +1 |
| 05:19:53.975 UTC | Card 8,037 MiB, peak 8,157, target 9,727, DXGI budget 10,041. Pool 2,811 / 3,600 MiB, level 0, no-room 0, refused 0. |
| 05:20:11.375 UTC | 154 presents at 30.0 FPS, median 33.3 ms, P99 34.0 ms, no dropped draws. GPU wait averaged 0.0 ms. A separate title-thread counter recorded **one 10.6 ms pipeline wait**. |

**Why it stopped.** DRED reported a GPU page fault at `0x44992c000`. Two recently freed objects overlapped that address, an unnamed heap (type 25) and `texture 1024x1024 f71 flags 0x0` (type 34, BC1_UNORM). A stale texture reference is a plausible explanation. The last sample had 1,690 MiB of target headroom. There is no evidence of budget exhaustion in this capture. This short session cannot settle the separate long-session memory-growth report.

**Where progress stopped.** The host counted 57,736 submissions started and 57,725 finished. The removal report covered six flights 57726–57731 with 156 lists. After two 32-list submissions and a completed prelude, the first incomplete breadcrumb was `0/162 Some(64)`, corresponding to submission 57728, graphics fence 62035, list 0. Its first logged pair was `61035531f438567c` / `b75f06eeffbba0d3`. Compute `3e7c51f5a390d0f0` also appeared in 57727 list 25. [Microsoft's DRED guidance](https://learn.microsoft.com/en-us/windows/win32/direct3d12/use-dred) explains why these counters cannot identify the exact failing operation.

**Limits of the attribution.** Compaction counters went from zero at 05:19:23 to 288 moves, 4 MiB moved and 141 drops at 05:19:53. These are cumulative totals. The last sample preceded the fault by 22.4 s. Neither the allocator's identity, a move of this specific texture, the freeing submission nor the offending shader can be read from that snapshot. The local evidence is archived in `target/pass7d-crash-20261216-052016/` (play, launch, system and crash logs plus all three INIs).

## Pass #7E — 2026-12-16 · Texture descriptor lifetime and CPU preparation

Release SHA-256 `004A1B703B2252B47F8316C0066B983DCC7A32BB7806868AA814A80A3F56F522`.

* List-owned dynamic texture SRVs now receive dimension-matched nulls before the slots become reusable and the list drops its resource references. The existing slot allocator lock orders this against the next owner. Cached staged views already had separate cleanup. This closes a concrete stale-descriptor path. A direct connection to the 7D fault remains unverified.
* DRED names both ends of each texture relocation with a shared move ID, frame, dimensions, format and mip count. Compaction, deferred lists, direct upload, the budget controller and native image settings stay enabled.
* Adapted the [VODKA v0.7.6](https://github.com/skuza-oss/vodka/releases/tag/v0.7.6) per-list cache sizes. Each list caches 128 recently held shadow pointers in 64 two-way sets and 32 recent texture uses. The owning map and submission fences retain their existing roles.
* 1,082 library tests passed across formats, GPU, HLE and shader. Three additional D3D12 checks passed separately, covering dynamic slot cleanup, alias view release and detile readback. Both 7D and 7E validated and created pipelines for all 27 local samples (5 vertex/pixel, 18 compute, 4 mesh, 4 replacements, 0 refused). All 27 DXIL files matched byte for byte. This checks sample shader output only. Moving reflections, rain and mission stability still need gameplay evidence.

### 7E · Play7E, isolated X Clarity control

Three Route 1 rides used a copy of the crash settings and separate save and log directories. Exit 0 after about 246 seconds. The camera started moving at 08:49:17 UTC and the last ride finished 189 s later. No DRED removal was logged. The routes do not reproduce the original mission.

| Finish UTC | Camera error, m | Frames | FPS | 1% | 0.1% | P99 ms | Longest ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| 08:50:14 | 25.71 | 1,663 | 29.98 | 21.19 | 12.72 | 40.071 | 85.57 |
| 08:51:21 | 0 | 1,669 | 30.00 | 25.39 | 23.40 | 37.552 | 44.88 |
| 08:52:26 | 0 | 1,665 | 30.00 | 24.98 | 22.35 | 38.022 | 45.47 |
| Warm mean | 0 | | **30.00** | **25.185** | **22.875** | **37.787** | |

The final report counted 7,801 relocations (395 MiB) and 8,953 cache drops. Compaction ran extensively with no fault in this test. It remains possible that a specific ordering triggers the failure. The last reported peak was 9,231 MiB with a final OS budget of 9,427 MiB. Streaming pressure reached 4, the largest transition recorded 7,860 refusals, and the final no-room counter was 462. A smaller OS budget than Play7C and differences between explicit and default-valued settings prevent a clean comparison. The FPS cap bounds any throughput inference.

**Log correction for 7D and 7E.** The old message says “thinned” when a pressure level changes. [The active hook](apps/larp/src/hooks.rs#L2034) subtracts only the configured `texture_drop()`. It does not call `band_drop(band)`. Thus a high pressure level records demand and refusals. It cannot establish a two-level mip drop or guarantee that requested detail arrived in time.

### 7E.1 · Deployed 16 December 2026

* Keep the selected texture detail and report `configured_mip_drop` and `adaptive_band_calls` alongside pressure so a log can distinguish requests from actual use of the optional adaptive policy.
* Defer the D3D12MA pool statistics query until the non-managed budget path actually needs it. The managed path discards that value. Growth limits and reserve calculations stay unchanged.
* Adapt [VODKA #2454](https://github.com/skuza-oss/vodka/pull/2454) to iterate retained mip levels in order. Only the error diagnostic materializes the temporary vector. Tested 1,000 range combinations including empty ranges and the first peeked level.
* 1,083 library tests passed (58 formats, 526 GPU, 283 HLE, 216 shader). All three additional D3D12 tests passed.

**Deployment** — Verified SHA-256 `A9CCE22E767F6921543E383C74655B78F77D76C8B8B4A2C05150A411F1179347` in the release output, isolated test and installed `bin/larp.exe`. Previous 7D image preserved and verified at `bin/larp.pass7D-A7CA3877.exe.bak`. All 27 shader samples validated and built D3D12 pipelines. DXIL hashes matched 7D for every sample. Launcher settings, the shader cache contents required for gameplay and the user's saves needed no reset.

#### Play7E1 · X Clarity gameplay check, 30 FPS cap

Route 1 was the workload. **X Clarity was the active Play preset.** This test checks pacing and whether the crash recurs. Use the separate Reference section for rendering throughput. The test used a copy of the incident settings, native 1080p TAAU, full requested texture detail, HDR, VSync and a requested 10,240 MiB card budget, with frame generation off.

| Finish UTC | Camera error, m | Frames | FPS | 1% | 0.1% | P99 ms | Longest ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| 09:01:06 | 21.68 | 1,669 | 29.98 | 22.38 | 17.79 | 39.494 | 60.16 |
| 09:02:12 | 0 | 1,673 | 30.00 | 25.68 | 22.56 | 37.083 | 46.19 |
| 09:03:19 | 0 | 1,670 | 30.00 | 25.50 | 23.93 | 37.565 | 42.17 |
| Warm mean | 0 | | **30.00** | **25.590** | **23.245** | **37.324** | |

Exit 0. No device removal in three rides spanning about 190 s from first route start to final result. The final memory report recorded 4,227 relocations (227 MiB), 4,990 cache drops and 785 no-room events. Peak card usage was 9,616 MiB, and the final OS budget was 9,814 MiB. The run included a 1,177 ms loading hitch at 09:00:01 UTC before the first ride at 09:00:09. The original gameplay crash remains unconfirmed on the exact mission.

Relative to Play7E, warm P99 fell 0.463 ms. Seconds with any frame ≥42 ms fell from 4 to 3 of 110 overall but rose from 1 to 3 of 12 at seconds 26–31. The OS budget changed between sessions. These small differences do not isolate an optimization.

The pool reached 3,727 / 3,728 MiB at 09:01:06, with `refused=21093` at the level 2 transition. Pressure later reached 4. Every transition reported `configured_mip_drop=0`, `adaptive_band_calls=0` and `card_over=false`. The next streaming investigation should track when the requested mips arrive and why loads are refused while the pool is full. This is separate from the zero-pressure 7D page fault.

#### Reference A/B · Route 1, 60 FPS cap · 16 December

**Throughput comparison.** Both sessions used the launcher's Reference configuration, Series X 1920×1080 TAAU, sharpening 0.5, HDR, full requested textures, Anti-Lag 2, FG off, no forced card budget or VSync, no GPU profiling, six above-normal translators and two Opus workers. Each saved `frame_rate = 60`. Both logs confirmed `tearing=true vsync_requested=false`. The benchmark route alone does not select this preset. Play7E and Play7E1 above used the 30 FPS Play cap.

Ran the installed 7E.1 first, then the verified 7D backup from separate copies of the R8_7D profile. Both exited 0 with no logged GPU removal. Raw data and logs are under `profiles-7c/Ref7E1` and `profiles-7c/Ref7D`. The saved picture and switch sets matched. Both first rides had about 6,617 m of maximum camera offset, so only rides 2–3 with zero error enter the warm means.

| Build | Finish UTC | Ride | Frames | FPS | 1% | 0.1% | P99 ms |
|---|---|---:|---:|---:|---:|---:|---:|
| 7E.1 | 09:07:53 | 1 | 2,165 | 38.24 | 20.84 | 16.90 | 40.849 |
| 7E.1 | 09:08:59 | 2 | 2,031 | 35.87 | 24.42 | 22.00 | 38.954 |
| 7E.1 | 09:10:05 | 3 | 2,008 | 35.47 | 23.61 | 20.33 | 39.245 |
| 7D | 09:12:18 | 1 | 2,106 | 37.21 | 19.89 | 13.91 | 41.595 |
| 7D | 09:13:23 | 2 | 1,994 | 35.23 | 23.19 | 19.29 | 40.296 |
| 7D | 09:14:28 | 3 | 1,961 | 34.64 | 23.12 | 20.45 | 39.908 |

| Warm metric | 7D | 7E.1 | Change |
|---|---:|---:|---:|
| Average FPS | 34.935 | **35.670** | +2.10% |
| 1% low FPS | 23.155 | **24.015** | +3.71% |
| 0.1% low FPS | 19.870 | **21.165** | +6.52% |
| Median frame time, ms | 28.367 | **27.761** | −0.606 |
| Mean ride P99, ms | 40.102 | **39.0995** | −1.0025 |
| Seconds with a frame ≥42 ms | 20/112 | **12/112** | −8 |
| Same count in seconds 26–31 | 7/12 | **4/12** | −3 |

Both sessions reached streaming pressure 4. The reported card peaks were 9,307 MiB (7D) and 9,277 MiB (7E.1). The largest refusal counts at transitions were 7,013 and 1,985. Across 20 complete host windows per build, preparation averaged 5.20 vs 5.06 ms but draws also differed (7,337 vs 7,120 per frame). These two warm rides per build are encouraging. Different OS budgets, draw counts, run order and cache history limit attribution. Against the earlier R8_7D mean of 35.59 FPS, 7E.1 was just 0.08 FPS ahead. No sustained 60 FPS claim or proof of a permanent mission crash fix.

The [comparison tool](tools/compare_rides.py) now prints the recorded cap and warns when ride averages are within 0.1 FPS of that cap. It rejects mixed presentation, cap and card-budget switches in addition to its picture and profiling checks.

## Pass #7F — 2026-12-16 · Slot-free retirement and streaming refusal telemetry

**Deployed binary:** `E:\Archives\larp-amd-4.7.3 - Amit\bin\larp.exe` (`SHA-256: A4CD2653F77F4F9468C63BC0294720EE25D3FBFC36F6666A4B7EBCBAAB37E6FA`; verified `7E.1` baseline preserved at `bin\larp.pass7E1-A9CCE22E.exe.bak`, `A9CCE22E767F6921543E383C74655B78F77D76C8B8B4A2C05150A411F1179347`). **`0%` shader cache rebuild** (`larp-shader` and `shaders/replace` untouched; all cached shaders and pipelines remain valid).

* **Priority 1 — Slot-free return order & immediate released-entry retirement:**
  * [`slotfree::finish_send`](crates/larp-gpu/src/slotfree.rs) now removes each ready pool slot from `WAITING` (and decrements `WAITING_COUNT`) *before* `texevents::slot_returning` and `descriptor::view_slot_returning` run, while still calling `push(slot)` last. Previously, `HostHeap::make_from` skipped `view.is_none()` clearing whenever `slotfree::waits(handle)` was true (in non-`diagnostics` builds), leaving freed pool slots' host descriptors and `HostHeap.kept` texture holds alive until the pool later reused the slot.
  * Ported [VODKA PR #2414](https://github.com/skuza-oss/vodka/commit/b3fd722) (`descriptor::forget` + `stage::retire_released` / `forgot_in`) so releasing a resource immediately detaches and retires any `TABLE`-backed `Ended::Kept` staged view once `VIEWS` is dropped instead of waiting for `stage::sweep()`.
* **Priority 2 — Non-consuming streaming refusal & mip-completion telemetry:**
  * Kept `pressure_tick`'s `REFUSED_TOTAL` counter and `elastic_tick`'s `REFUSED_FOR_BUDGET` counter completely untouched, and kept the budget controller and visual quality settings 100% unchanged before measuring the cause of `refused=21093` (`Play7E1`) / `refused=1985` (`Ref7E1`).
  * [`pager.rs`](crates/larp-gpu/src/pager.rs) adds independent cumulative refusal counters decomposing refusals by reason (`budget_map`, `budget_small`, `budget_overflow`, `room_block`, `room_commit_block`, `room_small_slot`, `room_commit_small`, `rolled_back_maps`), `RefusalKind` outcomes, `backoff` wait streaks and wait microseconds, requested map sizes and chunk size buckets (`<=64K`, `<=1M`, `<=4M`, `>4M`), and `GrowthReason` classification in `elastic_tick` (`grew_step`, `grew_partial`, `blocked_reserve_512m`, `blocked_ceiling`, `blocked_paused`, `blocked_card_over_target`, `non_budget_only`, `shrank_*`).
  * [`mips.rs`](crates/larp-gpu/src/mips.rs) tracks visible-mip `Change` completion latency (`opened_at -> complete`), upgrade/drop open counts, and aborted changes while keeping `r.shown` untouched on failed upgrades.
  * [`cardmem.rs`](crates/larp-gpu/src/cardmem.rs) logs `"streaming refusals breakdown"` on pressure transitions, on `SUMMARY_FRAMES` when refusals or `no_room` deltas occurred, and throttled (`>=150` frames) during active refusal bursts, plus adds `refused_interval` to `card memory summary`.
* **Verification (post-final edit):** `larp-formats` **`58 passed; 0 failed; 6 ignored`**, `larp-gpu` **`530 passed; 0 failed; 34 ignored`**, `larp-hle` **`283 passed; 0 failed; 5 ignored`**, `larp-shader` **`216 passed; 0 failed; 11 ignored`** (**`1,087 passed; 0 failed`** total), D3D12 ignored hardware checks **`3 passed; 0 failed`**, `test_compare_rides.py` **`5 passed`**, `git diff --check` clean, and `cargo build --release --offline --locked -p larp` succeeded.
* **Next measurements on `7F` (do before touching any budget policy):**
  1. **Done (`Ref7F` — `profiles-7c\Ref7F`, 16 Dec `09:57–09:59 UTC`):**
     * **Rides:** Run 1 (`09:57:11`, `6,625 m` camera offset): `36.72` avg (`21.16` / `16.68`, `41.654 ms` P99); Run 2 (`09:58:16`, warm): `35.24` avg (`21.12` / `11.98`, `40.711 ms` P99, one `118.5 ms` frame at `45.91 s` with system commit `40.2 / 41.1 GB`); Run 3 (`09:59:22`, warm): `35.06` avg (`23.30` / `20.54`, `40.469 ms` P99). Warm mean: **`35.150` FPS**, `22.210 / 16.260` lows, `28.239 ms` median, `40.590 ms` P99 (`20/112` seconds `>=42 ms`, `6/12` in `26–31 s`), **`no_room = 0`** across all 3 rides (`Ref7E1` had `7`), peak card **`9,356 MiB`** vs `9,551` target (`card_over=false`). *(Caveat: `Ref7F` ran with `LOG=info` via launcher default vs `Ref7E1`'s archived `intro.txt` + `cache_dir` flags.)*
     * **`streaming refusals breakdown` proof (across all `27` windows):** **`331,452 / 331,452` (`100%`)** of refusals were **pure `budget` refusals** (`budget_map = 239,852`, `budget_small = 91,600` causing `91,600` map rollbacks; single-window peak **`122,308` refusals / `40,884 MiB` requested in `4.47 s`** at frame `10,409`). **`room_block = 0`**, **`room_commit_block = 0`**, **`room_small_slot = 0`**, **`room_commit_small = 0`**, **`budget_overflow = 0`**, **`spin_waits = 0`**, **`mip_aborted = 0`**, **`no_room_delta = 0`**.
     * **Why the pool stalled at `3,600–3,751 MiB` (`ceiling = 4,080 MiB`):** `target_mb` (`9,551 MiB`) already deducts `~308 MiB` (`1/32` of `9,859 MiB` DXGI budget), and `auto::managed` subtracted **another `512 MiB` reserve** on top (`~820 MiB` total safety buffer), hitting **`blocked_reserve_512m` across `334` frames** (`growth_ceiling_ticks = 0`, `growth_step_ticks = 13`) when `card_mb = 9,226–9,287 MiB` still had `263–497 MiB` of headroom under `target_mb`, plus calm shrink dropped `3,751 -> 3,600 MiB` between bursts.
  2. **Next (`X Clarity`, 30 cap, VSync):** Play the Chapter 1 end chase past `145 s` in world + fast driving + stationary revisit on `7F` (`A4CD2653...`) to verify crash stability and capture `"streaming refusals breakdown"` under the 30-cap play profile before testing a bounded `auto::managed` reserve change in Pass `7G`.

## Pass #7G — 2026-12-16 (`0%` Cache Rebuild) · Managed streaming reserve & jagged-edge root cause

**Deployed binary:** `E:\Archives\larp-amd-4.7.3 - Amit\bin\larp.exe` (`SHA-256: 83768B8102E65A167828B59D37BBBA4038098FA58DF8ECD3162ED856AE405F69`; previous `7F` saved at `bin\larp.pass7F-A4CD2653.exe.bak` [`A4CD2653F77F4F9468C63BC0294720EE25D3FBFC36F6666A4B7EBCBAAB37E6FA`]; verified `7E.1` baseline preserved at `bin\larp.pass7E1-A9CCE22E.exe.bak` [`A9CCE22E767F6921543E383C74655B78F77D76C8B8B4A2C05150A411F1179347`]). **`0%` shader cache rebuild** (`larp-shader` and `shaders/replace` untouched; all cached shaders and pipelines remain valid).

* **Root fix from `Ref7F` telemetry ([pager.rs](crates/larp-gpu/src/pager.rs), [cardmem.rs](crates/larp-gpu/src/cardmem.rs)):**
  * [`Figures::target()`](crates/larp-gpu/src/cardmem.rs#L130) already subtracts `max(budget / 32, 160 MiB)` (~`308 MiB` on `9,859 MiB` DXGI budget) from `dxgi_budget`. `auto::managed` previously subtracted another `512 MiB` reserve on top (~`820 MiB` total), triggering `blocked_reserve_512m` across `334` frames whenever `headroom_mb` sat at `263–497 MiB` and pinning `pool_budget_mb` at `3,600–3,751 MiB` during `331,452` budget refusals.
  * Extracted `auto::MANAGED_RESERVE = 128 << 20` (`128 MiB`, keeping ~`436 MiB` total safety margin below DXGI budget while unlocking burst pool growth up to `4,080 MiB` ceiling when `headroom_mb > 128 MiB`), renamed `GrowthReason::BlockedReserve` label to `"blocked_reserve"`, synced `cardmem.rs`'s `reserve_mb` log field to `MANAGED_RESERVE >> 20`, and updated `pager::auto_tests` + `refusal_report_trigger_respects_transitions_summaries_and_cooldown`.
* **Crossed-scene memory offload audit:** Confirmed existing automatic unload paths already active without dropping active-scene fidelity: `pager.rs` unmaps crossed-scene pages and calls `VirtualFree(MEM_DECOMMIT)` on cold buddy blocks plus calm-shrinks `auto::managed` (`256 MiB` steps every `300` calm frames while `now >= live + 512 MiB` or immediately when `card > target`); `mips::Store::trim` (`kept_limit_with_room`) scales unused kept mips down toward `64 MiB` as VRAM fills while `texheap` compacts fragmented blocks; `heaps.rs` caps geometry slab slack at `16 MiB` + async heap release at `256 MiB`; `dstorage::inflate_cache` caps decoded zlib working set at `512 MiB` (`24–48 GiB` host RAM).
* **Jagged edges root cause (`X Clarity` on `3840×2160` monitor):** Inspected `settings.rs`, `hooks.rs`, `host.rs`, `planes.rs`, and live `play.log`. Even with `resolution = 1920x1080` and `DISPLAY_SIZE=1920x1080`, `X Clarity` sets `upscaler = off` (`Game Default TAAU`), which internally renders at **2/3 × 1080p = `1280×720`** (`apps/larp/src/hooks.rs#L1800`, `settings.rs#L390`) with `sharpen_intensity = 1`, AND the `3840×2160` HUD overlay forces a `3840×2160` swap chain (`host.rs#L15751`) where [`planes.rs`](crates/larp-gpu/src/planes.rs#L181) bilinearly stretches `1920×1080 -> 3840×2160`. Setting `upscaler = fsr` + `upscaler_mode = native` (1.0× internal `1920×1080` FSR Native AA) or `2560×1440` FSR Quality (`1712×960` internal) eliminates the `720p` internal stair-stepping.
* **Verification (post-final edit):** `larp-formats` **`58 passed; 0 failed; 6 ignored`** (+`1` doc-test), `larp-gpu` **`530 passed; 0 failed; 34 ignored`** (+`2` doc-tests), `larp-hle` **`283 passed; 0 failed; 5 ignored`** (+`4` doc-tests), `larp-shader` **`216 passed; 0 failed; 11 ignored`** (**`1,087 passed; 0 failed`** lib tests + **`7`** doc-tests), D3D12 ignored hardware checks **`3 passed; 0 failed`**, `git diff --check` clean, and `cargo build --release --offline --locked -p larp` succeeded (`2m 31s`).
* **Measured (`Ref7G` — `profiles-7c\Ref7G`, 16 Dec `13:53–13:55 UTC`, `Route 1 × 3`, `Reference` preset):**
  * **Rides (`camera_off_most = 0.0` on all 3 rides):**
    * Ride 1 (`13:53:12`, `56.6 s`, `2,088` f): **`36.88`** avg (`24.32` 1% / `21.38` 0.1% / `27.046 ms` med / `37.997 ms` P99, longest in-route `50.05 ms`)
    * Ride 2 (`13:54:17`, warm, `2,038` f): **`36.01`** avg (`24.14` 1% / `21.21` 0.1% / `27.610 ms` med / `38.509 ms` P99, longest in-route `49.17 ms`)
    * Ride 3 (`13:55:21`, warm, `2,039` f): **`36.01`** avg (`23.69` 1% / `21.40` 0.1% / `27.611 ms` med / `39.643 ms` P99, longest in-route `47.62 ms`)
  * **Warm mean (`Ref7G` vs `Ref7F` vs `Ref7E1`, Rides 2–3):**

| Warm metric (`Route 1`, `Reference` 60-cap) | `Ref7E1` (`A9CCE22E`) | `Ref7F` (`A4CD2653`) | **`Ref7G` (`83768B81`)** | `Ref7G` vs `Ref7F` | `Ref7G` vs `Ref7E1` |
|---|---:|---:|---:|---:|---:|
| Average FPS | 35.670 | 35.150 | **36.010** | **+2.45%** | **+0.95%** |
| 1% low FPS | **24.015** | 22.210 | 23.915 | **+1.705** | −0.100 |
| 0.1% low FPS | 21.165 | 16.260 | **21.305** | **+5.045 (+31.0%)** | **+0.140** |
| Median frame time, ms | 27.761 | 28.239 | **27.611** | **−0.628** | **−0.150** |
| Mean ride P99, ms | 39.0995 | 40.590 | **39.076** | **−1.514** | **−0.024** |
| Seconds `>= 42 ms` (all 112 s) | **12/112** | 20/112 | **12/112** | **−8** | 0 |
| Streaming pressure changes / max level | 6 / level 4 | 6 / level 4 | **0 / level 0** | **−6 / −4** | **−6 / −4** |
| Total `streaming refusals breakdown` (`Ref7F` `27` win vs `Ref7G` `17` win) | *(no split telemetry)* | 331,452 (`100%` budget) | **7,405 (`100%` budget)** | **−97.8%** | — |

  * **`streaming refusals breakdown` proof (`Ref7F -> Ref7G`):**
    * Total refusals collapsed **`331,452 -> 7,405` (`−97.8%`)**, `budget_map` **`239,852 -> 5,230`**, `budget_small` / `rolled_back_maps` **`91,600 -> 2,175`**, and single-window peak dropped **`122,308 -> 3,307` (`−97.3%`)**.
    * `growth_reserve_ticks` dropped **`334 -> 4`**, `growth_step_ticks` rose **`13 -> 25`**, and `pool_budget_mb` scaled dynamically up to **`3,888 MiB`** (vs stalled `3,751 MiB`).
    * Even under a ~`370 MiB` tighter OS DXGI budget (`9,475–9,488 MiB` in `Ref7G` vs `9,831–9,859 MiB` in `Ref7F`), peak card VRAM was **lower** (`9,202 MiB` vs `9,356 MiB`), `pressure` remained **`level = 0`** across the whole run, and `blocked_card_over_target` safely halted growth at `9,200 MiB` vs `9,191` target (`0` overruns above DXGI budget). `no_room = 12` occurred transiently under that tighter OS budget without triggering pressure or hurting pacing (`8/56` common seconds slower vs `Ref7F`; `48/56` matched or faster). *(Caveats: `Ref7G` had a lower OS DXGI budget than `Ref7F`, and `compare_rides.py` flagged `LARP_BENCH_ROUTE, LARP_LOG` vs `Ref7E1`'s older `intro.txt` launch flags.)*

## Pass 7H

**16 December 2026.** Isolated runs under `profiles-7c` use copied R8 test data, the shared warm cache and scripted intro inputs. No mission replay or live save changes. First rides are excluded from all warm comparisons. The first Diag7H ride had 6,617 m camera error. Route 1 cannot establish long-session stability or image quality in motion.

### Diagnostic run on installed 7G

`Diag7H` used Series X Reference, 1080p output, title TAAU, 60 cap, HDR, FG off, no forced VSync, `CARD_TIMES=1` and **`BENCH_PROFILE=1`**. Use the full mode for commands. Heap mode leaves the command columns zero-filled. Run `python -B tools/compare_rides.py "<profiles-7c>\Diag7H"` to reproduce the summary.

| Warm sample | Frames | Mip ops/frame | CPU prep ms | Texture stage ms | Mip encoding ms | Queue idle ms |
|---|---:|---:|---:|---:|---:|---:|
| Rides 2–3 | 3,965 | 147.3 | 5.076 | 2.139 | 0.455 | 2.563 |
| Seconds 26–31 | 395 | 188.7 | 5.752 | 2.448 | 0.580 | 4.323 |
| Frames ≥42 ms in seconds 26–31 | 9 | 992.7 | 13.441 | 7.539 | 3.193 | 11.465 |

The nine slow frames occurred in seven of twelve ride-seconds. Pipeline waits were zero in that subset. Texture bursts and queue starvation coincide. Timers overlap and worker events may cross a frame boundary. Across 3,488 frames in complete GPU reporting windows, graphics averaged 23.919 ms, including 5.114 ms between lists, of which 3.215 ms was waiting for a submission to be sent. RT builds averaged 1.961 ms. No separate title-barrier GPU duration was reported here. Do not assign older 4–6 ms estimates to this run.

The full warm profile recorded 2,617,805 title batches, 409,708 widened entries, 9,326 access fallbacks, zero exact FULL globals, zero sync waits and **zero promoted constant copies**. `LARP_SCOPED_BARRIERS` gates only the latter path in this build. Leave it unset. No title, BVH, alias or indirect ordering was relaxed.

### Candidate

`C9A436C44C363A33984BEE88B7389B1C80E7AE0AB58EFA1B1A8BCC07571C0CC1` walks closed host lists without collecting a Vec per title list, skips report-only host counts in live mode and calculates split targets lazily. Global barrier coalescing reuses the thread-local vector and keeps up to eight merged entries inline. Same first-match order, checks, access masks, shader sources and quality settings. The prefix read shortcut and short root constants already existed. GPU library tests passed (533, 34 ignored). These CPU changes do not eliminate the mip transfer work.

### Reference A/B decision

**Keep 7G installed.** The CPU experiment remains available in [the 7H candidate patch](patches/pass7h-cpu-candidate.patch) and `Ref7H\bin\larp.exe`. It was withdrawn from the active Rust sources. Both binaries translated, validated and created pipelines for all 27 QA shaders (5 vertex/pixel, 18 compute, 4 mesh). All emitted DXIL pairs matched byte for byte. This is sample coverage only.

| Warm Route 1 | FPS | 1% | 0.1% | P99 ms | ≥42 ms seconds /112 | ≥42 ms seconds 26–31 /12 | CPU prep ms/f | Draws/f |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Archived Ref7G | 36.010 | 23.915 | 21.305 | 39.076 | 12 | 8 | 5.000 | 7,158 |
| Control7H, 7G rerun | 35.770 | 23.550 | 20.450 | 39.148 | 16 | 4 | 4.929 | 7,138 |
| Ref7H, CPU candidate | 35.605 | 21.970 | 16.865 | 40.096 | 19 | 10 | 5.175 | 7,648 |

Ref7H ran first (14:16–14:18 UTC), then Control7H (14:20–14:22 UTC). All three rides exited cleanly in each session. Both warm pairs had zero camera error. The matched comparison reported identical picture and launch switches, including the 60 cap and profiling off. Archived Ref7G differs in explicit route/log flags. Both fresh runs stayed at pressure level 0. Session refusal deltas were 10,115 across 16 logged windows on the candidate and 14,829 across 17 on the control. Fewer refusals did not predict better lows. The candidate saw 7.1% more draws per frame and lost 0.165 FPS and 1.58 FPS at the 1% low. These samples do not isolate a causal slowdown or demonstrate a gain. Future work should focus on recording mip copies during bursts and submission gaps. Preserve state transitions, copy order, descriptor holds and fence retirement.

### RX 6750 XT play presets on 7G

These are **Play presets tested on Route 1**, separate from Reference. Each used three rides, Series X, 2560×1440 output, HDR10 on a 3840×2160 swap chain, VSync requested, tearing disabled, lock off (60 FPS cap), FG off, full texture detail, 16× AF, sharpening 0.2 and a 10,240 MiB soft card budget. The launcher settings and game logs agreed. Low is the Series X title value for reflections on this route. Mirrors were High. The first comparison changes only the FSR mode. The second changes only reflection quality on Balanced.

| Profile | FSR input | Reflections | Warm FPS | 1% | 0.1% | P99 ms | Seconds below 30 /112 | Seconds ≥42 ms /112 | Min sampled DXGI headroom MiB | Session refusal deltas |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Pristine7H | Quality 1712×960 | Title | 30.035 | 17.275 | 13.920 | 51.663 | 44 | 81 | −165 | 2,316,453 |
| Refined7H | Balanced 1488×832 | Title | 33.020 | 22.005 | 19.270 | 43.085 | 8 | 41 | +16 | 763,827 |
| Medium7H | Balanced 1488×832 | Medium | 33.185 | 20.755 | 14.935 | 43.558 | 5 | 39 | +96 | 510,196 |

Balanced gained 2.985 FPS and 4.73 FPS at the 1% low while rendering about 25% fewer internal pixels. Quality preserves more input detail. Neither guarantees 30 FPS. Both hit pressure level 4 even though Refined had fewer budget refusals. Reported peak card usage was 9,919 / 9,776 MiB respectively. At one point Pristine used 9,912 MiB against 9,747 MiB in the same telemetry record. A changing Windows budget can bind before the configured 10 GiB limit. This is evidence of pressure. Establishing a leak requires repeated measurements after the scene settles.

Headroom is the minimum of concurrent system budget minus card usage across both periodic and refusal records. Refusals sum `refused_total_delta` across whole sessions (37, 34 and 37 logged windows respectively). These are request counts including retries. The frame statistics use only warm rides 2–3. Each ride-second counts once if any frame took at least 42 ms.

**Use Series X Refined 1440p Balanced for pacing.** Try the 30 lock during normal play. All these tests ran with it off so the effect of the lock is unmeasured. The optional Medium reflections row uses exactly the same picture and switches as Refined apart from `reflection_quality=medium`. The title confirmed applying it. Its 0.165 FPS average difference is too small to call a speedup. Both warm rides had worse 0.1% lows (13.70 and 16.17 FPS versus 18.69 and 19.85). The longest warm frame rose from 54.0 to 82.8 ms. Medium also hit pressure level 4. One session per setting cannot isolate the cause of individual spikes. Inspect wet roads and car reflections during ordinary driving before judging image quality.

**Launcher installed** in `bin\launcher2.ps1` (SHA-256 `5CB0A8FF30C29F15D7AC48A20380B1EDAF18541EFB6CF2066BE264231504F8D3`), previous script saved as `launcher2.ps1.pre7H-A232CC6D.bak`. The [launcher patch](patches/amd-4.7.3-custom-launcher-7h.patch) applies to the pre-7H custom launcher. Refined and Pristine labels show the FSR mode. Lock state now restores from the entire matching preset, avoiding bleed between rows with the same resolution. GPU Profile has separate Transfers and Full rows. The installed script passed 25 preset and cap combinations in [the launcher test](tools/test_launcher_presets.ps1). The Presets page rendered successfully. Live launcher.ini, settings.ini, saves and 7G executable were left in place. Reopen the launcher to load the new rows. Reference remains selected.

**Final checks.** Six isolated sessions of three rides each exited 0 with no logged device removal or submission-order violations. After withdrawing the CPU trial, the final GPU suite passed 530 tests with 34 ignored and the analysis tool passed eight tests. The local rebuild in `target\release` produced `CDC903DCC5681839A3EA539AFE2BC0EAFE67BFC67A945D31A400B6F3C16FE4AD`. It has a different hash from the measured control and was neither benchmarked nor installed. Keep the measured live `83768B81` as the baseline.

## Pass 7I

- **Build (`0%` shader cache rebuild):** `target\release\larp.exe` deployed to [`E:\Archives\larp-amd-4.7.3 - Amit\bin\larp.exe`](file:///E:/Archives/larp-amd-4.7.3%20-%20Amit/bin/larp.exe) (`26,174,464` bytes, SHA-256 `76F267632FE82584635121B694D84502633256DFC4CB02DD126153988F653A67`). Verified `7G` (`83768B8102E65A167828B59D37BBBA4038098FA58DF8ECD3162ED856AE405F69`) backed up at `larp.pass7G-83768B81.exe.bak`.
- **Changes implemented:**
  - **7I-1 (`crates/larp-gpu/src/mips.rs`):** Moved mip heap compaction relocations (`texheap::relocate`) off the submission thread and outside `MIPS` onto `larp-mip-compact` (`THREAD_PRIORITY_BELOW_NORMAL`), re-validating every handle + store entry atomically under `MIPS` before queuing copies/exchanges (`LARP_COMPACT_TEXTURES=worker` default; `sync`/`always`/`0` supported).
  - **7I-2 (`crates/larp-gpu/src/pager.rs`):** Updated `backoff_refusal` to `std::thread::yield_now()` once past `REFUSAL_SPIN_THRESHOLD` instead of timer-rounded `wait_timeout_while` sleeps (`LARP_REFUSAL_PARK=1` restores parking).
  - **7I-3 (`crates/larp-gpu/src/list/thin.rs`, `list.rs`, `dstorage.rs`):** Enabled `DemandGuard` across blocking `Recording::wait` waits so active `larp-list` translators step transiently (`+1 -> +2` when `LARP_THIN_BOOST` != `0`; `LARP_THIN_PRIORITY=demand-highest` sets `0 -> +2`) and compressed `dstorage` workers yield briefly while `thin_waiters()` is true (`LARP_DSTORAGE_YIELD_US=0|off` disables).
  - **7I-4 (`E:\Archives\larp-amd-4.7.3 - Amit\bin\launcher2.ps1`):** Added `Last run` card (peak VRAM, DXGI budget, pressure max, refusals, DRED/hang check, latest benchmark summary), `System & files` / `Maintenance -> Health check` (binary SHA-256, FSR/SDL3 DLL check, RAM MT/s, pagefile), and `Custom presets` Save/Delete UI (`custom-presets.json`, pre-7I backup at `launcher2.ps1.pre7I.bak`).
- **Verification before deploy:**
  - `cargo test --offline --locked -p larp-formats -p larp-gpu -p larp-hle -p larp-shader`: `59` + `533` + `283` + `222` = `1,097` passed, `0` failed (`56` ignored).
  - D3D12 ignored GPU tests (`larp-gpu`): `3` passed, `0` failed (`every_rebound_stride_table_lives_until_the_list_is_released`, `a_dynamic_texture_slot_is_scrubbed_once_before_reuse`, `a_released_view_stops_holding_a_superseded_pool`).
  - `tools/test_compare_rides.py`: `8` passed, `0` failed.
  - `tools/test_launcher_presets.ps1`: `25 preset states passed`, plus `-Shot` renders verified on `Play`, `Presets`, and `Maintenance`.
- **Pending benchmark:** Run `Presets -> Reference | X 1080p TAAU | 60 cap -> Benchmark Route 1 x 3` to compare `7I` (`76F26763`) against `Ref7G` (`83768B81`), then test `Series X : Refined : 1440p` / `Pristine : 1440p` stability (and optional `LARP_SUBRENDER_WORKERS=6` A/B via `launcher.ini` `advanced`).
- **Measured (`Ref7I` — `profiles-7c\Ref7I`, 16 Dec `15:51–15:53 UTC`, `Route 1 × 3`, `Reference` preset, `76F26763`):**
  - Run 1 (`15:51:19`, excluded: `camera_off_most = 6,616.8`): `37.39 FPS`, `17.80` 1% low, `14.47` 0.1% low, `44.864 ms` P99.
  - Run 2 (`15:52:25`, warm `camera_off_most = 0.0`): `34.37 FPS`, `22.41` 1% low, `19.71` 0.1% low, `42.083 ms` P99 (`1,945` f).
  - Run 3 (`15:53:30`, warm `camera_off_most = 0.0`): `34.53 FPS`, `21.91` 1% low, `17.28` 0.1% low, `42.019 ms` P99 (`1,955` f).
  - **Warm mean vs `Ref7G` (`83768B81`) & `Control7H` (`83768B81`):**
    - `Ref7I`: **`34.450 FPS`** (`22.160 / 18.495` lows, `28.720 ms` med, `42.051 ms` P99, `27/112` `>=42 ms` seconds, `prep_ms 5.17`, `draws/frame 7,464`, `39,104` refusal deltas, peak `27,195`, `moved=3,071` / `190 MB`, `level=0`).
    - vs `Ref7G`: `36.010 FPS` (`23.915 / 21.305`, `39.076 ms` P99, `12/112` `>=42 ms`, `7,405` refusals) — `Ref7I` slower in `47/56` common seconds (`−1.560 FPS` / `−4.3%`).
    - vs `Control7H`: `35.770 FPS` (`23.550 / 20.450`, `39.148 ms` P99, `16/112` `>=42 ms`, `14,829` refusals) — `Ref7I` slower in `46/56` common seconds (`−1.320 FPS` / `−3.7%`).
  - **Observed signals and decision.** Multiple changes shipped together. Per-change causality remains untested.
    1. Frame 4278 logged 4,702 spin waits with zero reported spin wait ms and 27,195 budget refusals in 3.99 s. Keep parking enabled pending an isolated test.
    2. Boosting six translators may contend with other work on 6C/12T. The mixed run does not identify its share of the regression.
    3. **Action taken:** Preserved `7I` (`76F26763`) as [`larp.pass7I-76F26763.exe.bak`](file:///E:/Archives/larp-amd-4.7.3%20-%20Amit/bin/larp.pass7I-76F26763.exe.bak), **restored verified `7G` (`83768B81`) live**, kept `7I-4` launcher upgrades active, and reverted `7I-2` (`LARP_REFUSAL_PARK`) & `7I-3` (`LARP_THIN_BOOST`, `LARP_DSTORAGE_YIELD_US`) in source to safe `7G` defaults (opt-in only), leaving only `7I-1` (`worker` compaction) for an isolated future A/B.

## Handoff after Pass 7G · 16 December 2026

Historical snapshot. The [7H results](#pass-7h) supersede the recommendations below. Mission replay is unavailable. Use ordinary driving and revisiting the same area for the remaining long-session and visual checks.

**Read this first before changing code.** Amit wants maximum 1:1 visual fidelity and steady frame pacing on his **Ryzen 5 9600X (6C/12T), RX 6750 XT (`1002:73df`, RDNA 2 `gfx1031`, 12 GB VRAM, ReBAR on, 32 GB DDR5 @ 4800–5200 MT/s, `3840×2160` HDR10 display)** — strictly **no frame generation (`frame_generation = off`)** and **no destructive visual downgrades**.

### 1. Live Environment & Binaries (Current State)
- **Repo:** `C:\Users\amitk\Downloads\larp-amd-main` — Git `HEAD` is still `2509e42` (Pass 6E). **Passes 7A–7G live in the working tree** (modified Rust crates + `tools/` + `patches/` + `shaders/replace` retired RT deletions + `benchmark history.md` + `pass7-review.md` + `todo.md`). **Never run `git checkout --` or `git clean`**, and do not commit/push unless Amit asks.
- **Installed live executable (`E:\Archives\larp-amd-4.7.3 - Amit\bin\larp.exe`):**
  - **Active (`Pass 7G`):** `SHA-256: 83768B8102E65A167828B59D37BBBA4038098FA58DF8ECD3162ED856AE405F69` (`0%` shader cache rebuild vs `7E.1`/`7F`).
  - **Rollbacks preserved in `bin\`:** `larp.pass7F-A4CD2653.exe.bak` (`A4CD2653...`), verified baseline **`larp.pass7E1-A9CCE22E.exe.bak`** (`A9CCE22E767F6921543E383C74655B78F77D76C8B8B4A2C05150A411F1179347`), `larp.pass7D-A7CA3877.exe.bak`, `larp.pass7C-03FA8719.exe.bak`, `larp.pass7B-5521DB6D.exe.bak`, `larp.pass7A-BECB05CE.exe.bak`.
- **Archived benchmarks (`E:\Archives\larp-amd-4.7.3 - Amit\profiles-7c\`):** `Ref7E1`, `Ref7D`, `Ref7F`, `Ref7G`, `Play7E`, `Play7E1`, `R4`–`R8_7D`. Always archive `logs\`, `data\benchmark\`, `settings.ini`, `launcher.ini`, `options.ini`, and `exe-hash.txt` *before* any new run.
- **Save files (`E:\Archives\larp-amd-4.7.3 - Amit\data\7952987A\saves\0009000000000001\00000000-0000-0000-0000-00007952987a\`):** Restored English `SettingsProfileSettings~0b4e25fca06268d0` (`amit's original save.zip`) while keeping all downloaded `SARC0000..SARC0015` mission saves and `Player~333dc56ddffd8ea0` (Russian backup kept under `data\7952987A\temp\russian-SettingsProfileSettings.bak`). **Do not overwrite saves.**

### 2. What Passes 7F + 7G + Launcher Presets Completed
1. **Pass 7F (`slotfree.rs`, `descriptor.rs`, `descriptor/stage.rs`, `pager.rs`, `mips.rs`, `cardmem.rs`):**
   - Fixed `slotfree::finish_send` (`release_ready_slot`) ordering (`WAITING.remove` / `WAITING_COUNT` decrement *before* `slot_returning`/`view_slot_returning`, still keeping `push(slot)` last) so released pool slots scrub/detach stale descriptors cleanly.
   - Ported VODKA `PR #2414` (`descriptor::forget` -> `stage::retire_released` / `forgot_in`).
   - Added non-consuming refusal decomposition telemetry + `GrowthReason` + visible-mip completion latency counters (`Ref7F` proved `100%` of `331,452` refusals were pure budget refusals blocked by `blocked_reserve_512m`).
2. **Pass 7G (`pager.rs`, `cardmem.rs`, `0%` shader rebuild):**
   - Replaced `auto::managed`'s redundant `512 MiB` reserve (which stacked with `Figures::target()`'s `~308 MiB` DXGI margin into `~820 MiB`) with `pub(crate) const MANAGED_RESERVE: u64 = 128 << 20`, keeping `~436 MiB` total safety headroom below DXGI budget and unlocking `pool_budget_mb` growth up to `3,888 MiB`.
   - **`Ref7G` Route 1 proof:** Refusals fell **`97.8%` (`331,452 -> 7,405`)**, pressure stayed **`level 0`** (`0` transitions vs `6` to `level 4`), warm FPS rose **`35.150 -> 36.010`** (`0.1%` low `16.260 -> 21.305`, P99 `40.590 -> 39.076 ms`, `>=42 ms` seconds `20/112 -> 12/112`).
   - Audited crossed-scene offloading: `pager.rs` decommits cold buddy pages (`VirtualFree(MEM_DECOMMIT)`) + calm-shrinks `256 MiB` every `300` calm frames; `mips::Store::trim` (`kept_limit_with_room`) shrinks unused kept mips to `64 MiB` under pressure; `heaps.rs` uses `16 MiB` geometry slabs + `256 MiB` async release; `dstorage::inflate_cache` caps decoded RAM at `512 MiB`.
3. **Launcher `Presets` tab & Visual Fixes ([launcher2.ps1](file:///E:/Archives/larp-amd-4.7.3%20-%20Amit/bin/launcher2.ps1), backup `launcher2.ps1.bak`):**
   - **Root cause of jagged edges found:** `X Clarity` previously used `upscaler = off` (`Game Default TAAU`), which internally renders at **2/3 × 1080p (`1280×720`)** ([`hooks.rs#L1800`](apps/larp/src/hooks.rs#L1800), [`settings.rs#L390`](crates/larp-game/src/settings.rs#L390)), while the `3840×2160` HUD forces a `4K` swap chain (`host.rs#L15751`) stretched bilinearly (`planes.rs#L181`).
   - **Root cause of distant blur & `>30 FPS` spikes found:** `upscaler_mode = balanced` (~`832p` internal) + console `2x–8x` anisotropic filtering blurred distant geometry/roads, and missing `EVEN_PACING=1` (`frame.rs#L241`) allowed catch-up frames `<33.33 ms` after slow frames.
   - **Rebuilt Presets (`vignette = off`, `motion_blur = off`, `frame_generation = off` on ALL presets; `ANISOTROPY=16` on all Play presets; per-row `Lock 30 FPS: ON/OFF` toggle enforcing `frame_rate=30` + `VSYNC=1` + `EVEN_PACING=1`):**
     - **Pristine Tier (`Max Fidelity, No FG`):** `Series X : Pristine : 1440p` *(Recommended: FSR Quality ~`960p -> 1440p`, `0.2` sharp)*, `Series X : Pristine : 1080p` *(1.0× FSR Native AA)*, `Series X : Pristine : 4K` *(FSR Quality ~`1440p -> 4K`)*, plus `Series S : Pristine : 1440p / 1080p / 4K` *(Series S + High shadows/mirrors/tessellation/water, Medium reflections, Ultra textures)*.
     - **Refined Tier (`Heavy-Scene Headroom, No FG`):** `Series X : Refined : 1440p / 1080p`, `Series S : Refined : 1440p / 1080p`.
     - **Benchmarking (untouched 60-cap):** `Reference | X 1080p TAAU | 60 cap` & `GPU Profile | X 1080p TAAU | 60 cap`.
   - Note: `Reference` currently remains active in `launcher.ini`/`settings.ini` from `Ref7G`; Amit should click `Apply & Play` on `Series X : Pristine : 1440p` (or `1080p`) for gameplay.

### 3. Next Steps for Pass 7H (Recommended Order)
1. **Live visual & stability verification on Play presets (no code change yet):** Have Amit play **`Series X : Pristine : 1440p`** (`ANISOTROPY=16`, `EVEN_PACING=1`, `Lock 30 FPS: ON`) including the **Chapter 1 end chase past `145 s` in world** and fast driving -> stationary revisit, confirming crisp edges/distant objects, locked `<=30 FPS`, and zero `0x887A0005` fault + healthy long-session VRAM. *(If `object_detail_distance` / `imposter_quality` still looks too aggressive on distant geometry, test `imposter_quality = high` cleanly in `All graphics options` while watching VRAM.)*
2. **Pass 7H GPU throughput & pacing (`0%` shader cache rebuild first — see `todo.md` Track 3):**
   - Benchmark **`LARP_SCOPED_BARRIERS=1`** on `Route 1` (`Benchmarking -> Reference` vs `Ref7G`), or inspect `GPU Profile` (`CARD_TIMES=1; BENCH_PROFILE=heap`) on `7G` to see if **Pass 7H** should tackle:
     1. **`title barriers` (`4.12–5.65 ms/frame`, `611–725 cmds/f`):** Audit scoped barriers (`vodka #2554`, BVH UAVs `#6757`, `48426bae580a080c` hair IB barriers).
     2. **Submission planner & CPU prep (`vodka #2478`, `#2469`, `#2450`, `#2440`, `#2473`):** `send_as_prepared` gained `+0.61 ms/f` (`5.0 ms/f` prep left); audit prefix read-index elision and small root-constant allocs.
     3. **`no_room = 12` / `texheap` defragmentation** during burst streaming when DXGI budget is tight (~`9.48 GiB`).
   - Only after `larp-gpu` / `larp-hle` opportunities are exhausted, test shader compiler PRs (`vodka PR #2511` / `#2512`, keeping RDNA 2 offline DXIL + RGA verification mandatory because shader edits trigger a 20–30 min cache rebuild).

## Gemini handoff for Pass 7F

**16 December 2026 · Start here before changing code.** Amit wants the best sustainable FPS and frame pacing on a Ryzen 5 9600X (6C/12T) and RX 6750 XT (12 GB, RDNA 2), with native 1080p Series X image quality. Preserve clear edges, moving car reflections, rain, wet roads, lighting, glass, driving audio and tear-free gameplay. He wants a durable fix and measured results. This is a conversation summary and a proposed work plan. **7F has not been implemented.**

### Establish the baseline first

- Repo `C:\Users\amitk\Downloads\larp-amd-main`. At handoff, Git HEAD `2509e42` covers only through **6E**. Passes 7A–7E.1, launcher patches, tests and notes are in the working tree, including untracked files. Check `git status --short`, `git diff` and untracked sources. Preserve them before editing. A clean checkout of HEAD would lose the current work. The seven removed RT replacements and their paired files were intentionally retired.
- Install `E:\Archives\larp-amd-4.7.3 - Amit`. The folder name and `BUILD.txt` do not identify the running image. Recheck SHA-256 and live settings before assuming this is still current.
- **Installed 7E.1** `bin\larp.exe` SHA-256 `A9CCE22E767F6921543E383C74655B78F77D76C8B8B4A2C05150A411F1179347`. This is the control and rollback target for 7F. **7D backup** `bin\larp.pass7D-A7CA3877.exe.bak` SHA-256 `A7CA38775DAD8336C0B519C9D64B2A443F050D84F5D77B5AAA7AB7A7707D2A7B`. 7D is the build that crashed.
- Read [optimizer.md](optimizer.md), [the implementation audit](pass7-review.md) and [todo.md](todo.md). Older checklist items below describe past passes. Do not apply their old INIs to the live install. The user's custom presets live in `bin\launcher2.ps1` and `bin\launch2.ps1`. Preserve them. The repo has patch snapshots in `patches/`.
- Before each launch, archive the prior `logs/play.log`, any `play.log.err`, launch/system logs, `data/benchmark` including per-run INIs and curves, game settings, crash log, launcher/options INIs, EXE hash and test delta. The next launch can overwrite evidence. The 7D incident archive is local under `target/pass7d-crash-20261216-052016/`. Keep it out of cleanup and public commits.

### What Amit corrected and what the runs show

**Route 1 selects the ride. The preset determines the cap.** Amit caught that the 30 FPS results were from the Play preset. Keep these measurements separate.

| Purpose | Preset and settings | Evidence in `profiles-7c` |
|---|---|---|
| Throughput | **Benchmarking → Reference**, Series X, 1080p TAAU, 60 cap, HDR, FG off, full requested textures, direct uploads, no forced VSync, card budget or GPU profiling | `Ref7D` and `Ref7E1` |
| Diagnosis | **GPU Profile** on both sides, same picture, `CARD_TIMES=1` and `BENCH_PROFILE=heap`. Return to Reference for reported FPS. | Save traces in new folders |
| Stability and visuals | **Play → X Clarity**, native 1080p TAAU, 30 cap, HDR, VSync, `HEAP_DIRECT=1`, `CARD_BUDGET_MB=10240`, FG off | `Play7E` and `Play7E1`. 7E.1 warm 30.00 FPS, 25.59 / 23.245 lows, 37.324 ms P99 |

The fresh Reference comparison immediately above measured **34.935 → 35.670 FPS**, 1% **23.155 → 24.015**, 0.1% **19.870 → 21.165**, P99 **40.102 → 39.0995 ms**. Seconds containing a frame ≥42 ms fell from 20 to 12 of 112, including 7 to 4 of 12 in seconds 26–31. First rides had ~6,617 m camera error. Only rides 2–3 matched. Earlier 7D scored 35.59 FPS, 7A scored 36.13 on a different day. Treat small gains as provisional. 60 is a cap, not achieved sustained performance. The Play comparison actually worsened in seconds 26–31 (1 → 3 of 12).

**Keep the working changes.** 7B integrated amd-4.7.4 including the mip-bias default, RT fixes, WindowCull ordering, controller and audio changes. 7D kept offload with mixer-only MMCSS and smaller decoder pools on 12 threads. R5 changed four audio controls, so it did not prove preemption. 7E.1 added dynamic texture SRV cleanup, DRED relocation names, VODKA v0.7.6 cache ideas, retained-mip iteration and lazy allocator statistics. See the 7D and 7E sections above for details. Verify future upstream candidates against local code and actual workloads before porting.

### Priorities in order

1. **Protect against another GPU fault.** See “7D X Clarity gameplay crash” above. At 236 s process / 145 s in world, exit `0x887A0005`, reason `0x887A0006`, DRED VA `0x44992c000` overlapped a recently freed heap and a 1024×1024 BC1 texture. Last memory sample was 8,037 MiB, target 9,727, pressure 0. The first incomplete breadcrumb, nearby shaders and cumulative compaction counters cannot identify the culprit. 7E.1 cleared a real stale-slot path in [descriptor/host.rs](crates/larp-gpu/src/descriptor/host.rs). Clean rides do not prove the exact mission is fixed. Recheck the same save and scene beyond 145 s in world. If it recurs, preserve DRED names, move ID, frame, queue, fences and last successful submit before relaunch. Trace the descriptor owner and last GPU reader through list completion, `texevents::Hosted`, `host::retire` and the backing allocation. Preserve fence and ownership rules.
2. **7F first engineering task — explain streaming refusals before changing the budget.** In Play7E1 the pool reached 3,727 / 3,728 MiB with `refused=21093` at one transition and `card_over=false`. Treat these as refusal events, not unique textures. In [pager.rs](crates/larp-gpu/src/pager.rs), `pressure_sample` uses `REFUSED_TOTAL`, but `elastic_tick` reacts to `REFUSED_FOR_BUDGET`. Log separate interval deltas without consuming either controller's counters. Correlate requested sizes, retry counts, current/next pool budget, growth blocked reason, live bytes, DXGI target/headroom, 512 MiB reserve, no-room events and time to a complete visible mip. Use bounded aggregate telemetry. Check both seconds 26–31 and fast driving. If refusals are mostly non-budget, investigate placement and retention first. If budget-bound, test one bounded growth policy with the existing safety margins. Verify that a failed upgrade keeps the last complete texture.
3. **Preserve clarity and test long-session memory.** [The active hook](apps/larp/src/hooks.rs#L2034) uses `texture_drop()`. Older logs incorrectly said pressure automatically thinned mips. 7E.1 logged `configured_mip_drop=0` and `adaptive_band_calls=0` even at level 4. Missing loads can still affect visible quality. Replay the Chapter 1 end chase, then revisit the same stationary view after recovery. Compare repeated loops and idle samples for live vs retained memory by pool, heap slack, pending releases, OS budget and peak. A 10,240 MiB request is not a hard residency guarantee. A single high-water mark cannot establish or dismiss a leak. Capture matched moving and stationary views of reflections, rain, wet roads, night windows and cutscenes.
4. **Then address hitches and GPU cost.** Separate loading, first-use PSO waits and repeatable gameplay stalls. 7C saw a 739 ms first-use hitch. Check mesh/pixel pair `57f14319286ba704` / `6640418835bb9c52`. Correlate CPU prep, storage, mip bursts and queue idle time with GPU timestamps. Re-profile title barriers and heavy shaders before changing them. Test one change per build. A single bundled run cannot isolate a cause.

### Do before accepting a candidate

- Use fresh isolated folders and copies of the same starting save and settings. Keep the main install on Play settings. For each build apply Reference, Route 1 × 3, fixed benchmark settings off, `LOG=info`. Verify the saved per-ride `[settings]`, `[switches]`, timestamps, frame counts, camera error and live swap-chain flags. Check for leftover environment overrides. Report ride 1 separately and compare matched warm rides 2–3. Rerun a mismatched ride. Repeat in reversed build order for marginal gains.
- Report raw rides, warm averages and lows, mean per-ride P99, longest frames, ≥42 ms seconds, pipeline waits, pressure transitions, VRAM peaks and visual observations. Include hashes, settings, controls, caveats and rollback in this file. Distinguish measured results from hypotheses.
- From the repo root, reproduce the checks below. The last build passed 1,083 library tests, three separate D3D12 checks and 27/27 sample shader validations and PSOs with identical DXIL versus 7D. Five comparison-tool tests passed. Revalidate shaders for compiler changes. Matching sample DXIL alone cannot certify visual parity.

```powershell
$profiles = 'E:\Archives\larp-amd-4.7.3 - Amit\profiles-7c'
python -B tools/compare_rides.py "$profiles\Ref7D" "$profiles\Ref7E1"
python -B -m unittest discover -s tools -p test_compare_rides.py
cargo test --offline --locked --lib -p larp-formats -p larp-gpu -p larp-hle -p larp-shader
cargo test --offline --locked -p larp-gpu --lib -- --ignored --test-threads=1 a_dynamic_texture_slot_is_scrubbed_once_before_reuse a_released_view_stops_holding_a_superseded_pool gpu_detile_readback_without_debug_layer
cargo build --release --offline --locked -p larp
git diff --check
```

### Don'ts and rollback

- Do not hide a regression with lower resolution, coarser mips, sharpening, reduced reflections, skipped draws, frame generation or changed caps. Do not enable Wave32 globally. It previously produced jagged tiles. Keep full pipeline waits and default shader indexing unless testing an isolated hypothesis.
- Do not disable compaction, deferred lists, VSync in Play, DRED, audio offload or memory guards as a permanent workaround. Avoid arbitrary retirement delays, a forced 420 MiB mip cache or a second budget writer. R7 changed two settings together. Direct-only remains the baseline. ReBAR and GPU upload mapping were verified earlier. Do not advise BIOS changes from one capability flag.
- Do not wipe caches, remove profiles/backups, overwrite saves, reset Git, bulk-stage unrelated edits, commit or push without Amit's direction. Preserve the user's launcher. Avoid wholesale upstream merges and claims based on another GPU's numbers.
- Before deploying, close the test cleanly, confirm no active game, verify the candidate matches the tested hash and preserve a separate verified copy of 7E.1. If crashes, missing assets, visual regressions or repeatable pacing regressions appear, keep the evidence and restore the last verified 7E.1 binary and matching settings. Do not silently fall back to the crashing 7D build.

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
- [ ] **Pass #8 / 8.1 GPU fault** — Pass 8 (`DC56A0B3CA2E898127A31A1A782BF88FD461CD1E87F05256A58F78CA21BC4C36`) failed at submission 8537, list 0. 8.1 restored the global barrier in [rt.rs](crates/larp-gpu/src/rt.rs) while retaining 8A compiler changes and paced compaction. It failed again. See [the 8.1 recheck](#pass-81-recheck).
- [ ] **Visual verification** — inspect moving reflections, glass, rain and wet surfaces against the reference.
