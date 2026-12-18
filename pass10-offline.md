# Pass 10A and 10C offline review · 17 December 2026

**Keep 8.4 installed.** The new x64 release is a local candidate. The [incident](benchmark%20history.md#pass-10--green-screen-during-diag10_takesplit--17-december-2026) remains unattributed. No launcher, game, GPU validation, benchmark or deployment was run. There are no new FPS or stability results.

## Build and rollback

| File | SHA-256 |
| --- | --- |
| Installed 8.4 and extracted rollback `bin/larp.exe` | `FE719C73177FC8C875FB45FEB17FAD36CF97DA479AE274FB02F580533B07225A` |
| [8.4 rollback ZIP](dist/pass10a/rollback-8.4-FE719C73.zip) | `035C689B70FE75648D496CB7C1DA895B8E67D52766EB5F8E7B532EAD68DE8732` |
| [Candidate ZIP with symbols](dist/pass10a/pass10a-offline-79942C39.zip) | `F322C13254C19BBBDD63E077E260BB2BEC518353656B2B965A70B401FFF30CF8` |
| Candidate `bin/larp.exe` | `79942C393D6CD7250D7AD04D9CC1126481252222EA23F2F0CD3A225F7B08A66D` |
| Candidate `symbols/larp.pdb` | `7F492823F352FC1C70A92A82C11E3E61F82F5A91B08FBD670A16E8C38323733D` |

Both local ZIPs include checksums and a README. The rollback restores only the executable. Its source was the installed `bin/larp.exe`, checked against both the 8.4 history and the incident hash record. A fresh staged extraction matched all 26,249,216 bytes. Leave settings, runtime files, saves and caches in place. If a later binary change needs reversing, close LARP and the launcher, extract into an empty folder, verify the executable hash above, preserve the outgoing executable, replace only `bin/larp.exe` and recheck its hash. No launch is needed.

Built the existing modified working tree over `2509e42` with rustc 1.98.1, x86_64-pc-windows-msvc, generic release, fat LTO and line tables. The candidate includes earlier local work and the changes below. The PE CodeView GUID and age match the PDB. The PDB contains the current SHA-256 digests of `host.rs`, `host/cardwait.rs` and `list/thin.rs`. The old `target/release/larp.exe` is still the failed diagnostic `4637664B`. Keep it out of the launcher. Packages and logs are local ignored files.

## Recovery and correctness

- **Recovery boundary.** Verified the first 511,999 bytes against the pre-repair fragment. The final 1,024 bytes of that prefix occur once in Git blob `e126abf6e84f91fe2f6b0a971259485e7704c17f`. The suffix starts at byte offset 506,541. Compared with a plain splice, the saved recovery has [three diff hunks](target/pass10a/splice.diff) covering the early pieces switch, its timing and heap cut timing. Compared the [current source with that recovery](target/pass10a/host-review.diff). No matching pre-reboot source checksum was found among the 14 candidate Git blobs checked. Exact source identity remains unverified.
- **Submission order.** [Host submission](crates/larp-gpu/src/host.rs#L11195) starts accounting before uploads. Ordinary title submissions drain queued heap work first, then pieces once, then owned uploads and a copy signal. Only an explicit `LARP_PIECES_FIRST=1` moves the early pieces drain. Internal submissions skip that early title block. The [late drain](crates/larp-gpu/src/host.rs#L11460) still covers both paths. Sparse mappings precede dependent copies, the copy queue waits on tiles, and both async and synchronous submissions call `behind_copies` before the consuming lists. The heap cut follows the last upload signal. No queue, barrier or placement policy changed.
- **Recording ownership.** [The tagged view snapshot](crates/larp-gpu/src/list/thin.rs#L1279) supplies both the object reference and the copied words. A valid title reference must exist during the call. The recording owns handed-off references under the chunk mutex. Local references are released on reset, queued references on translated close or recording destruction. The repeated-reference shortcut spans chunks because pins survive until close, and resets on leave. A descriptor already dangling before the call or an unsynchronized write during the snapshot remains outside this guarantee.
- **Translation and use.** [Both clears](crates/larp-gpu/src/list.rs#L1807) use a single host allocation for the view and list usage. [Draw binding](crates/larp-gpu/src/draw.rs#L3475) checks slot order, depth, live allocation identity and replay state. A typed null keeps its output slot and has no allocation to pin. The [list's named map](crates/larp-gpu/src/host.rs#L12613) holds the exact allocation through reset. The two recent-use caches only accelerate lookups. Reset clears cached keys with the owning maps. Per-thread CPU view caches check the invalidation epoch and keep recent slots pinned across invalidations.
- **Retirement correction.** The relay lands only a completed prefix and checks removal before normal retirement. The synchronous path previously published `FINISHED` before checking removal. [It now checks first](crates/larp-gpu/src/host.rs#L11866), preventing a removal wakeup from authorizing reclamation through that counter. [Event waits](crates/larp-gpu/src/host/cardwait.rs#L36) now reject failures even with the watchdog disabled. Only a signalled event completes the wait. Finite timeouts continue waiting. The test covers status classification. No actual device loss was induced.

## Pass 10C findings

The single saved profile from the failed session, `2026-12-17_08-50-22.csv`, contains 2,136 rows. Its SHA-256 is `ABBF4DEEE833EB32CE5900F8C79438336BBC7A2B4640D23B7E06ACB70E634E89`. Used only to check instrumentation. Values below are summed CPU microseconds per frame, with nearest-rank percentiles. They cannot identify a particular lock holder, establish causality or measure a candidate speedup.

| Historical counter | Mean | Median | P95 | P99 | Max |
| --- | ---: | ---: | ---: | ---: | ---: |
| PiecesTakeUs | 413.05 | 1 | 2,595 | 6,710 | 15,332 |
| PiecesTakeLockUs | 433.55 | 0 | 2,619 | 6,703 | 15,327 |
| PiecesTakeSettleUs | 34.29 | 2 | 154 | 405 | 805 |
| PiecesTakeReapUs | 3.38 | 2 | 12 | 18 | 28 |

**Measurement correction.** [`pieces::take`](crates/larp-gpu/src/pieces.rs#L857) can lock solely to settle completed releases. [`pieces_send`](crates/larp-gpu/src/host.rs#L8319) used to skip the parent timer on an empty result. On 109 frames the lock counter exceeded the parent, including 83 with a zero parent. The candidate records the parent before the empty return. This also counts idle checks during profiling. Clock rounding and counter sampling across frame boundaries still apply. `SmallPiecesUs` covers only the early call. Avoid adding overlapping counters or comparing old and new parent totals as a speedup.

**Contention sources, in investigation order**

1. The submitter holds the submission mutex while acquiring `pieces::STATE`. [`make`](crates/larp-gpu/src/pieces.rs#L668) can hold that same state across free-range scans, sparse allocation, new GPU buffer creation, shadow publication and descriptor invalidation. [Sparse span creation](crates/larp-gpu/src/sparse.rs#L369) can take the registry lock and allocate tiles. These are plausible long holds. Lock acquisition time also includes scheduling delay.
2. [Release](crates/larp-gpu/src/pieces.rs#L518) invalidates staged entries under the state lock. Settlement may take the shadows write lock and invalidate ranges. Detached buffer and span destruction already takes place after unlocking. `PiecesTakeReapUs` also includes queue detachment, unlocking and waiter notification.
3. Upload allocation and title memory reads already run outside the state lock. [Publication](crates/larp-gpu/src/pieces.rs#L793) revalidates the piece ID and queues the copy while locked. The byte counter covers both reservations and queued bytes, but a drain zeros it even if another writer is still preparing its copy. Check in-progress reservation accounting before splitting the queue.

**Next experiment.** Measure hold time by owner separately from wait time. Prioritize buffer creation and sparse spans, then invalidation and range scans. If creation dominates, reserve under lock, allocate outside it and revalidate the generation before publishing, with rollback on failure. Preserve FIFO copy order, the late drain, tile ordering, byte reservations and completion-based reuse. Skipping a busy drain could let a list consume stale data. The mutex implementation remains unchanged pending attribution.

## Offline validation

The [release build](target/pass10a/release.log) and [diagnostics check](target/pass10a/diagnostics.log) completed with warnings. The [debug](target/pass10a/repeat-debug.log) and [release](target/pass10a/repeat-release.log) allowlists both passed 28/28. Each included one stress run followed by 19 additional runs. Across these 40 runs, all 61,440 recordings and 122,880 test resources passed the checks. The other 552 Rust tests were filtered out. All [17 Python tests](target/pass10a/python.log) passed. The [offline audit output](target/pass10a/audit.log) records source digests and profile statistics.

The [test script](tools/test_pass10_offline.ps1) builds the Rust library test harness and runs an exact CPU-only allowlist. The stress case uses six producer threads and six workers with hostless back lists. Each run creates 1,536 recordings and 3,072 refcounted stand-ins. It crosses chunk boundaries, overwrites descriptors, abandons open lists and races title release with close translation. It checks chunk completion and destruction counts. GPU resources, image quality, DRED on hardware and actual fence behavior still need separately authorized validation.

## Pass 10C implementation

**Offline build 9B311B8B.** The [10C package](dist/pass10c/pass10c-offline-9B311B8B.zip) includes the 10A lifetime changes plus the queue changes below. It is separate from the installed executable. [Package verification](target/pass10c/package.log) matched the executable and PDB identity and found the current source digests for all six reviewed Rust files. Both builds emitted an existing shader manifest warning. The shader source and cache source hashes were identical in 10A and 10C. Cache keys fall back to the source hashes.

| 10C file | SHA-256 |
| --- | --- |
| ZIP | `58F7AD3006978489078818B411D8ADE2FB2FD2F515EB7DE3E54513E4E7535079` |
| Executable | `9B311B8BB422AC7B9091095A7065AE51162296F3530373DECC9DA450126F7A8F` |
| Symbols | `C8BF5249049585ABAA118E77389B7EC50ADFAB6CA532AAF73045E46FCCEE0C5B` |

**Validation.** The [release build](target/pass10c/release.log) and [diagnostics check](target/pass10c/diagnostics.log) succeeded with warnings. [Debug](target/pass10c/tests-debug.log) and [optimized](target/pass10c/tests-release.log) each passed 30/30 selected CPU tests. Each profile included both stress cases in the first run and repeated them 19 more times. Across 40 runs, six queue producers made 245,760 reservations, cancelled 61,440 and published 184,320 copies. All were drained in publication order with zero remaining bytes. The recording test separately checked 61,440 recordings and 122,880 test resources. [19 Python tests](target/pass10c/python.log) passed. The other 552 Rust tests were excluded from the CPU allowlist.

**Live installation.** Verified that the main `launcher.cmd` invokes `bin/launcher2.ps1` and the adjacent `launch2.ps1` resolves its own `bin/larp.exe`. The installed 8.4 executable matched the rollback ZIP byte for byte. Both scripts parsed, the configured title executable and all six runtime files listed by the launcher were present, and [25 preset checks](target/pass10c/launcher-check.log) passed. No files in the installation were changed. No gameplay test was performed.

**Changes isolated from 8.4 and the archived 10A package**

- [Upload reservation and cutting](crates/larp-gpu/src/pieces.rs#L650) share one acquisition. A successful, uncontended upload from the current arena takes two table locks including publication, down from three. Driver allocation on a miss and reading title memory remain outside the lock. The common critical section is slightly longer, so the net latency effect requires measurement.
- [Pending copies](crates/larp-gpu/src/pieces/pending.rs) account separately for reserved bytes still being written and queued bytes. Previously a drain could clear a writer's reservation, then its cancellation could subtract from a different upload. Publication transfers the charge under the table lock after generation validation. A drain detaches the ready vector in publication order. Drains that free room and cancelled reservations wake waiters after unlocking. The 256 MiB soft limit, single oversized allocation rule and one-second escape remain. Correct accounting can increase backpressure under load.
- [Piece creation](crates/larp-gpu/src/pieces.rs#L710) skips an overlap scan and sort that only fed diagnostics. The range index and its use by fills and releases remain enabled. GPU buffer creation and sparse span allocation remain serialized. Neither the early nor late drain can skip a contended lock when work is due.

**Interpreting future data.** Only the new `LARP_BENCH_PROFILE=pieces` mode times table owners. It uses transfer profiling with draw and barrier counters disabled. [The comparison tool](tools/compare_rides.py#L93) separates submission waits in microseconds from hold times in nanoseconds. It ranks average occupancy for all frames and for frames with at least 1 ms of cumulative submission lock acquisition in `pieces::take`. New buffer, sparse span and invalidation timers overlap the owner totals. Upload hold timing starts after the capacity check and excludes condition-variable sleep. Room waits and timeouts are counts. Frame boundaries can split related samples. Occupancy in the same frame cannot identify the exact blocking thread. Extra timing calls can alter contention. No hardware results or FPS gains are claimed.

**Additional offline check.** A [local synthetic harness](target/pass10c/queue-smoke.rs) used the queue, extracted wait and drain functions, and ride CSV writer with host calls stubbed. It forced 50 waits, alternating 25 cancellations and 25 drains. The [CSV reader](target/pass10c/smoke.log) recovered all 50 waits and zero timeouts. This verifies accounting and wakeups under that schedule only.

Run the current offline checks from the workspace root. Preserve the existing 10A build directory.

```powershell
cargo build --offline --locked --release -p larp --bin larp --target-dir target/pass10c/build
cargo check --offline --locked -p larp-gpu --features diagnostics
./tools/test_pass10_offline.ps1 -StressRuns 20
./tools/test_pass10_offline.ps1 -Release -StressRuns 20
python -B -m unittest discover -s tools -p 'test_*.py'
```
