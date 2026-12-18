"""Summarize a Route 1 session or compare two launch folders with LOG=info.

Use CARD_TIMES=1 and BENCH_PROFILE=heap on both sides for GPU and transfer
timings, or BENCH_PROFILE=1 for command counts too. Keep profiling off
for final FPS measurements. The last session
in results.csv must match play.log. Flat benchmark archives also work.
"""
import argparse
import csv
from collections import defaultdict
from datetime import datetime, timedelta, timezone
from math import ceil
from pathlib import Path
import re
from statistics import mean


def rows(path):
    with path.open(encoding="utf-8-sig", newline="") as src:
        return list(csv.DictReader(src))


def fields(path):
    text = path.read_text(encoding="utf-8-sig")
    picture, switches = text.split("[settings]")[1].split("[switches]")
    return picture.strip(), dict(line.split(" = ", 1) for line in switches.splitlines() if " = " in line)


def describe_run(route, picture, switches, selected):
    """Show the recorded settings, even for a Route 1 run with a Play cap."""
    settings = dict(line.split(" = ", 1) for line in picture.splitlines() if " = " in line)
    parts = [f"Route {route}"]
    for key in ("resolution", "upscaler", "upscaler_mode", "reflection_quality", "frame_rate", "frame_generation"):
        if key in settings:
            parts.append(f"{key}={settings[key]}")
    for key in ("LARP_FRAME_RATE", "LARP_VSYNC", "LARP_EVEN_PACING", "LARP_CARD_BUDGET_MB"):
        if key in switches:
            parts.append(f"{key}={switches[key]}")
    print(" | ".join(parts))
    limit = switches.get("LARP_FRAME_RATE", settings.get("frame_rate", ""))
    if limit.isdecimal() and int(limit) > 0:
        near = sum(abs(float(row["average_fps"]) - int(limit)) <= 0.1 for row in selected)
        if near:
            print(f"{near}/{len(selected)} rides within 0.1 FPS of the {limit} FPS cap. "
                  "Use these for pacing only. Higher throughput may be hidden.")


def stamp(line):
    return datetime.fromisoformat(line.split()[0].replace("Z", "+00:00"))


def host_reports(log):
    pattern = re.compile(
        r"([\d.]+) ms preparing: .*?the GPU had work of ours queued (\d+)% .*?([\d,]+) draws/frame"
    )
    previous = None
    for line in log.splitlines():
        if "ms preparing:" not in line:
            continue
        match = pattern.search(line)
        now = stamp(line)
        if previous and match:
            yield previous, now, float(match[1]), int(match[2]), int(match[3].replace(",", ""))
        previous = now


def reports(log):
    # One report covers the time since the preceding report. Only keep
    # windows fully inside a measured ride. The lead-in lasts about 1.56 s.
    previous = None
    for line in log.splitlines():
        if "the card's time by what ran (LARP_CARD_TIMES)" not in line:
            continue
        now = stamp(line)
        start, previous = previous, now
        if start is None:
            continue
        m = re.search(r"over (\d+) frames: graphics queue ([\d.]+) ms.*?compute queue ([\d.]+) ms", line)
        if not m or not int(m[1]):
            raise ValueError("Unrecognized GPU summary")
        missed = re.search(r"([\d.]+) marks not taken", line)
        if missed and float(missed[1]) > 0:
            raise ValueError("GPU timestamp buffer overflow")
        zones = {"graphics queue": float(m[2]), "compute queue": float(m[3])}
        text = line.split("longest stretch in ms): ", 1)[1].split("; the draws of all pipelines")[0]
        for part in text.split("; "):
            match = re.fullmatch(r"(.+) ([\d.]+) \([\d.]+, [\d.]+\)", part)
            if match:
                zones[match[1]] = float(match[2])
        yield start, now, int(m[1]), zones


def pieces_summary(frames):
    """Compare mutex occupancy with wait-heavy frames, without assigning causality."""
    holds = ("Make", "Release", "Upload", "Publish", "Fill", "Access", "Take")
    nested = ("NewBuffer", "SparseSpan", "Invalidate")
    required = {"PiecesTakeLockUs", "PiecesRoomWaits", "PiecesRoomTimeouts"}
    required.update(f"PiecesHold{k}Ns" for k in holds)
    required.update(f"Pieces{k}Ns" for k in nested)
    if not frames or any(not required.issubset(r) for r in frames):
        raise ValueError("Missing pieces mutex counters")

    waits = sorted(int(r["PiecesTakeLockUs"]) for r in frames)
    busy = [r for r in frames if int(r["PiecesTakeLockUs"]) >= 1000]
    print("Pieces lock wait ms per frame",
          {"mean": round(mean(waits) / 1000, 3), "p99": waits[ceil(.99 * len(waits)) - 1] / 1000,
           "max": waits[-1] / 1000}, "frames >=1 ms", len(busy), "of", len(frames))
    print("Pieces upload room", {k: sum(int(r[k]) for r in frames)
                                 for k in ("PiecesRoomWaits", "PiecesRoomTimeouts")})
    for label, sample in (("all", frames), ("wait >=1 ms", busy)):
        if not sample:
            continue
        def averages(prefix, names):
            values = {k: round(mean(int(r[f"{prefix}{k}Ns"]) for r in sample) / 1e6, 4) for k in names}
            return dict(sorted(values.items(), key=lambda pair: -pair[1]))
        print(label, "mean mutex hold ms/frame", averages("PiecesHold", holds))
        print(label, "nested work ms/frame (overlaps holds)", averages("Pieces", nested))


def profile_summary(frames, slow, mode):
    if not frames:
        return
    if mode.strip().lower() == "pieces":
        pieces_summary(frames)
    burst = [r for r in frames if r.get("second") and 26 <= int(r["second"]) <= 31]
    spikes = [r for r in burst if float(r["frame_ms"]) >= 42]
    for label, sample in (("all frames", frames), ("slowest 1% per ride", slow),
                          ("seconds 26-31", burst), ("seconds 26-31 >=42 ms", spikes)):
        if not sample:
            continue
        print(label, len(sample), "frames, mean mip ops", round(mean(int(r["MipOps"]) for r in sample), 1),
              "mean ms", {k[:-2]: round(mean(int(r[k]) for r in sample) / 1000, 3)
                          for k in ("QueueIdleUs", "PrepUs", "TextureStageUs", "MipSendUs", "MipEncodeUs",
                                    "PipelineWaitUs", "HeapSendUs", "ExecuteUs") if k in sample[0]})
    # Transfer-only CSVs have zero-filled command columns.
    if mode.lower() in ("1", "true", "on"):
        print("Full profile command totals", {k: sum(int(r[k]) for r in frames)
              for k in ("TitleBatches", "FullGlobals", "SyncWaits", "Widened", "AnyAccess", "ConstantCopies",
                        "EligibleSources", "ScopedSources", "FallbackSources") if k in frames[0]})


def analyze(root, warm):
    bench = root / "data/benchmark"
    if not bench.is_dir():
        bench = root
    path = root / "logs/play.log" if bench != root else root / "play.log"
    log = re.sub(r"\x1b\[[0-9;]*m", "", path.read_text(encoding="utf-8-sig", errors="replace"))
    system = tuple(re.findall(r"^(?:console|build) +(.+)$|host device: selected .*?adapter=(.+)$", log, re.M))
    windows = list(reports(log))
    summaries = list(host_reports(log))
    host = []
    data = rows(bench / "results.csv")
    selected = []
    gpu = defaultdict(list)
    frames = []
    curves = []
    config = set()
    flags = []
    slow = []
    count = 0
    rides = [line for line in log.splitlines() if "camera_off_most=" in line]
    starts = re.findall(r"benchmark: the ride starts route=(\d+)\b", log)
    data = data[-len(rides):]
    if not rides or len(rides) != len(data) or len({row["time_utc"] for row in data}) != len(data):
        raise ValueError(f"{root}: need a complete session with LOG=info and results.csv")
    if len(starts) != len(rides):
        raise ValueError("Expected a single route per ride")
    for i, line in enumerate(rides):
        if i < warm:
            continue
        if not 0 <= float(re.search(r"camera_off_most=(\S+)", line)[1]) <= 0.01:
            print(root.name, "skipping camera mismatch", i + 1)
            continue
        end = stamp(line)
        row = data[i]
        sec = row["time_utc"]
        if abs((end - datetime.fromisoformat(sec).replace(tzinfo=timezone.utc)).total_seconds()) > 2:
            raise ValueError("Ride timestamp mismatch")
        if int(row["frames"]) != int(re.search(r"\bframes=(\d+)", line)[1]):
            raise ValueError("Frame count mismatch")
        selected.append(row)
        stem = sec.replace(" ", "_").replace(":", "-")
        picture, switches = fields(bench / "settings" / (stem + ".ini"))
        if row["route"] not in ("all", starts[i]):
            raise ValueError("Logged route differs from CSV")
        config.add((system, starts[i], picture))
        flags.append(switches)
        curve = bench / "curves" / (stem + ".csv")
        if curve.exists():
            seconds = rows(curve)
            if [int(r["second"]) for r in seconds] != list(range(1, len(seconds) + 1)):
                raise ValueError("Incomplete curve")
            curves.append(seconds)
        profile = bench / "profiles" / (stem + ".csv")
        if profile.exists():
            samples = rows(profile)
            if len(samples) != int(row["frames"]):
                raise ValueError("Partial profile")
            frames.extend(samples)
            slow.extend(sorted(samples, key=lambda r: float(r["frame_ms"]))[-ceil(len(samples) / 100):])
        start = end - timedelta(seconds=float(row["seconds"]))
        host.extend(s[2:] for s in summaries if start <= s[0] < s[1] <= end)
        for left, right, n, zones in windows:
            if start <= left < right <= end:
                count += n
                for name, value in zones.items():
                    gpu[name].append((n, value))
    if not selected:
        raise ValueError(f"{root}: no matched warm data")
    print(root.name, len(selected), "rides", count, "GPU report frames")
    if len(config) == 1:
        _, route, picture = next(iter(config))
        describe_run(route, picture, flags[0], selected)
    requested = int(flags[0].get("LARP_BENCH_RUNS", "0"))
    if requested > len(rides):
        print(f"Warning: {len(rides)} of {requested} requested rides finished")
    for label, pattern in (
        ("deferred lists", r'deferred lists: .*?(threads=\d+ priority="[^"]+")'),
        ("audio decoding", r"Opus decoded .*?(on=\w+ threads=\d+)"),
        ("swap chain", r"swap chain: presenting .*?(tearing=\w+[^\n]*)"),
    ):
        match = re.search(pattern, log)
        if match:
            print(label, match[1])
    print({k: round(mean(float(r[k]) for r in selected), 3)
           for k in ("average_fps", "low_1_fps", "low_01_fps", "median_ms", "p99_ms")})
    if any(s != flags[0] for s in flags):
        raise ValueError("Switches changed during the session")
    if host:
        print(len(host), "complete host windows, simple means",
              {k: round(mean(values), 3)
               for k, values in zip(("prep_ms", "queued_pct", "draws_per_frame"), zip(*host))})
    curve_mean = []
    if len(curves) == len(selected):
        curve_mean = [mean(float(r["fps"]) for r in group) for group in zip(*curves)]
        n = len(curve_mean)
        for lo, hi in ((1, n), (26, 31)):
            if hi > n or hi < lo:
                continue
            sample = [r for curve in curves for r in curve[lo - 1:hi]]
            spikes = sum(float(r["longest_ms"]) >= 42 for r in sample)
            below = sum(float(r["fps"]) < 30 for r in sample)
            print(f"seconds {lo}-{hi}: {mean(curve_mean[lo - 1:hi]):.2f} FPS, "
                  f"{spikes}/{len(sample)} ride-seconds with a frame >=42 ms, "
                  f"{below}/{len(sample)} below 30 FPS")
    if frames and len(frames) != sum(int(r["frames"]) for r in selected):
        raise ValueError("Missing profile for a selected ride")
    profile_summary(frames, slow, flags[0].get("LARP_BENCH_PROFILE", ""))
    memory = [dict(re.findall(r"\b(\w+)=(\d+)", line)) for line in log.splitlines()
              if "card memory summary" in line]
    if memory:
        print("periodic memory maxima", {k: max(int(m[k]) for m in memory if k in m)
              for k in ("card_mb", "peak_card_mb", "no_room", "level", "refused") if any(k in m for m in memory)})
    breakdowns = [dict(re.findall(r"\b(\w+)=(\d+)", line)) for line in log.splitlines()
                  if "streaming refusals breakdown" in line]
    # A burst can fall between periodic memory reports. Pair usage only
    # with the system budget in the same log line, never with a prior peak.
    margins = [int(m[key]) - int(m["card_mb"])
               for records, key in ((memory, "system_budget_mb"), (breakdowns, "dxgi_budget_mb"))
               for m in records if "card_mb" in m and int(m.get(key, 0)) > 0]
    if margins:
        print(f"Minimum sampled DXGI headroom: {min(margins)} MiB across {len(margins)} session samples")
    deltas = [int(m["refused_total_delta"]) for m in breakdowns if "refused_total_delta" in m]
    if deltas:
        print(f"Session refusal deltas: {sum(deltas)} total in {len(deltas)} logged windows, peak {max(deltas)}")
    # A short refusal burst may fall entirely between periodic summaries.
    events = [line for line in log.splitlines() if "streaming pressure:" in line and "card_over=" in line]
    if events:
        highest = max(events, key=lambda line: int(re.search(r"\brefused=(\d+)", line)[1]))
        print(len(events), "pressure changes. Largest refusal count at a change:",
              stamp(highest).isoformat(), highest[highest.rindex("level="):])
    # Top-40 zone omissions are unknown, never zero. Only compare zones
    # visible throughout both samples. Queue totals already include zones.
    full = {name: sum(n * ms for n, ms in pairs) / count
            for name, pairs in gpu.items() if count and sum(n for n, _ in pairs) == count}
    if not full and flags[0].get("LARP_CARD_TIMES") == "1":
        print("No complete GPU coverage. Check LOG=info and CARD_TIMES=1.")
    return config, full, flags[0], curve_mean


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("candidate", type=Path, nargs="?")
    parser.add_argument("--skip", type=int, default=1)
    args = parser.parse_args()
    if args.skip < 0:
        parser.error("--skip must be nonnegative")
    a, left, first, old_curve = analyze(args.baseline, args.skip)
    if len(a) != 1:
        parser.error("Mixed route or picture settings")
    if args.candidate is None:
        if left:
            print("GPU ms/frame (complete windows only, overlapping categories)")
            for key in sorted(left, key=left.get, reverse=True)[:12]:
                print(f"{left[key]:7.3f}  {key}")
        return
    b, right, second, new_curve = analyze(args.candidate, args.skip)
    if len(a | b) != 1:
        parser.error("System, route or picture settings differ")
    changed = {k for k in first.keys() | second.keys() if first.get(k) != second.get(k)}
    if changed:
        print("Changed switches:", ", ".join(sorted(changed)))
        if changed & {"LARP_FRAME_RATE", "LARP_VSYNC", "LARP_NO_TEARING", "LARP_EVEN_PACING", "LARP_CARD_BUDGET_MB"}:
            parser.error("Frame cap, presentation or card budget switches differ")
        if changed & {"LARP_CARD_TIMES", "LARP_BENCH_PROFILE", "LARP_GPU_TIMING"}:
            parser.error("Profiling modes differ")
    if old_curve and new_curve:
        slower = sum(new < old for old, new in zip(old_curve, new_curve))
        print(f"Candidate slower in {slower}/{min(len(old_curve), len(new_curve))} common seconds")
    if not left or not right:
        return
    print("GPU ms/frame (overlapping categories, do not sum)")
    for key in sorted(left.keys() & right.keys(), key=lambda k: left[k] - right[k]):
        print(f"{left[key]:7.3f} {right[key]:7.3f} {right[key]-left[key]:+7.3f}  {key}")


if __name__ == "__main__":
    main()
