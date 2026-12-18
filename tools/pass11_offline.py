"""Read the completed Pass 10 archives only. Print Pass 11 observations as JSON."""
import argparse
from collections import defaultdict
from contextlib import redirect_stdout
from datetime import timedelta
import hashlib
import io
import json
from pathlib import Path
import re
from statistics import mean, median

from compare_rides import analyze, rows, stamp


LIVE = "fe719c73177fc8c875fb45feb17fad36cf97da479ae274fb02f580533b07225a"
DIAG = "a2b8944c7b07316b4d5c080f847af3480942d00bd070b7586e9c1325c1e5abca"
SPLIT = "5d3b892181eefb2e1afc73c84e589a36e8b42be51f828d3445eb106897546ec1"
# Expected changes relative to Control. Never discover sessions by globbing.
OFF = {"LARP_HEAP_DIRECT": "0"}
NO_UPLOAD = {**OFF, "LARP_FED_GPU_UPLOAD": "0"}
REF = {"LARP_CARD_TIMES": None, "LARP_BENCH_PROFILE": None}
SESSIONS = {
    "Diag10_Control": (DIAG, {}),
    "Diag10_NoDirect": (DIAG, OFF),
    "Diag10_NoGpuUp": (DIAG, NO_UPLOAD),
    "Diag10_NoCoalesce": (DIAG, {**NO_UPLOAD, "LARP_HEAP_COALESCE": "0"}),
    "Diag10_ObjDirect": (DIAG, {"LARP_OBJECT_DIRECT": "1"}),
    "Diag10_PiecesSplit": (SPLIT, {"LARP_PIECES_FIRST": "0"}),
    "Diag10_PiecesFirst": (SPLIT, {"LARP_PIECES_FIRST": "1"}),
    "Ref10_HD1_A1": (LIVE, REF),
    "Ref10_HD0_B1": (LIVE, {**REF, **OFF}),
    "Ref10_HD0_B2": (LIVE, {**REF, **OFF}),
    "Ref10_HD1_A2": (LIVE, REF),
}
GAP = "between lists"
SENT = GAP + ": a submission sent and not begun"
ZONES = [GAP, GAP + ": a submission not yet sent", GAP + ": lists of one submission",
         SENT, SENT + ", behind a wait for the copy queue"]
METRICS = ("frame_ms", "PrepUs", "QueueIdleUs", "TextureStageUs", "EventDrainUs",
           "MipUploadBytes", "SmallSendUs", "SmallPiecesUs",
           "ExecuteUs", "CopySignalUs", "CopyLists", "MipBarrierRecordUs", "MipCopyRecordUs",
           "TitleBatches", "GlobalEntries", "Widened", "HeapCopyBytes", "MipCopyRegions")
SCORES = ("average_fps", "low_1_fps", "low_01_fps", "p99_ms")


def eligible(row):
    return int(row["HostFrames"]) == 1 and int(row["PipelineWaitUs"]) == 0


def pairs(ride):
    """Greedy closest pair first, without replacement, within a single ride."""
    peers = defaultdict(list)
    for i, row in enumerate(ride):
        if eligible(row) and float(row["frame_ms"]) < 42:
            peers[row["second"]].append(i)
    edges = []
    for i, row in enumerate(ride):
        if not eligible(row) or float(row["frame_ms"]) < 42:
            continue
        for j in peers[row["second"]]:
            distances = [abs(int(row[k]) - int(ride[j][k])) / max(floor, int(row[k]) * .2)
                         for k, floor in (("HeapCopyBytes", 2 << 20), ("MipCopyRegions", 32))]
            if max(distances) <= 1:
                edges.append((sum(distances), i, j))
    used = set()
    for _, i, j in sorted(edges):
        if i not in used and j not in used:
            used.update((i, j))
            yield ride[i], ride[j]


def summarize(rides):
    frames = [r for ride in rides for r in ride]
    slow = [r for r in frames if float(r["frame_ms"]) >= 42]
    matched = [pair for ride in rides for pair in pairs(ride)]
    return dict(frames=len(frames), slow=len(slow), eligible_slow=sum(map(eligible, slow)),
                pipeline_wait_frames=sum(int(r["PipelineWaitUs"]) > 0 for r in frames),
                matched=len(matched),
                totals={k: sum(int(r[k]) for r in frames)
                        for k in ("FullGlobals", "SyncWaits", "EventUploads")},
                median_prep_delta_us=median(int(a["PrepUs"]) - int(b["PrepUs"])
                                            for a, b in matched) if matched else None,
                means={k: mean(float(r[k]) for r in frames) for k in METRICS},
                delta={k: mean(float(a[k]) - float(b[k]) for a, b in matched)
                       for k in METRICS} if matched else None)


def complete_windows(log, warm, marker):
    ends = [stamp(line) for line in log.splitlines() if "camera_off_most=" in line]
    if len(ends) != 3:
        raise ValueError("Expected three completed rides")
    bounds = [(end - timedelta(seconds=float(r["seconds"])), end)
              for end, r in zip(ends[1:], warm)]
    previous = None
    for line in log.splitlines():
        if marker not in line:
            continue
        left, previous = previous, stamp(line)
        if left and any(start <= left < previous <= end for start, end in bounds):
            yield line


def copy_windows(log, warm):
    """Unweighted means of complete periodic reports. Their frame counts are absent."""
    windows = []
    for line in complete_windows(log, warm, "the copy queue per frame (LARP_CARD_TIMES)"):
        m = re.search(r"([\d.]+) lists, ([\d.]+) fence signals; host submissions put "
                      r"behind it ([\d.]+), of them ([\d.]+) it had not reached", line)
        if not m:
            raise ValueError("Unknown copy report")
        windows.append(tuple(map(float, m.groups())))
    if not windows:
        raise ValueError("Missing complete copy reports")
    return dict(windows=len(windows), **dict(zip(("lists", "signals", "new_dependencies", "waits"),
                                                map(mean, zip(*windows)))))


def copy_lead(log, warm):
    """Frame-weighted copy-tagged gaps, including the short-lead subset."""
    windows = []
    for line in complete_windows(log, warm, "the time submissions stood sent and not begun"):
        m = re.search(r"over (\d+) frames, .*?behind a wait for the copy queue ([\d.]+) ms in "
                      r"([\d.]+) stretches, of them ([\d.]+) ms in ([\d.]+) before a submission "
                      r"sent under 1 ms before", line)
        if not m or not int(m[1]):
            raise ValueError("Incomplete copy wait coverage")
        windows.append((int(m[1]), tuple(map(float, m.groups()[1:]))))
    count = sum(n for n, _ in windows)
    if not count:
        raise ValueError("Missing complete wait reports")
    keys = ("ms", "stretches", "short_ms", "short_stretches")
    return dict(frames=count, **{k: sum(n * v[i] for n, v in windows) / count
                                 for i, k in enumerate(keys)})


def study(root):
    results = {}
    baseline = None
    for name, (digest, expected) in SESSIONS.items():
        folder = root / name
        if hashlib.sha256((folder / "bin/larp.exe").read_bytes()).hexdigest() != digest:
            raise ValueError(f"{name}: archived executable mismatch")
        bench = folder / "data/benchmark"
        data = rows(bench / "results.csv")
        log = re.sub(r"\x1b\[[0-9;]*m", "", (folder / "logs/play.log").read_text(encoding="utf-8-sig"))
        camera = re.findall(r"camera_off_most=(\S+)", log)
        if len(data) != 3 or len(camera) != 3 or any(not 0 <= float(v) <= .01 for v in camera[1:]):
            raise ValueError(f"{name}: incomplete or mismatched rides")
        with redirect_stdout(io.StringIO()):
            config, gpu, flags, _ = analyze(folder, 1)
        if baseline is None:
            baseline, control = config, flags
            if any(flags.get("LARP_" + k) != "1" for k in
                   ("BENCH_PROFILE", "CARD_TIMES", "D3D12_DRED", "HEAP_DIRECT")):
                raise ValueError("Unexpected control switches")
        changes = {k: flags.get(k) for k in flags.keys() | control.keys() if flags.get(k) != control.get(k)}
        if len(config) != 1 or config != baseline or changes != expected:
            raise ValueError(f"{name}: unexpected system, route, picture or switches")
        warm = data[1:]
        if digest == LIVE:
            results[name] = {k: mean(float(r[k]) for r in warm) for k in SCORES}
            continue
        rides = []
        for r in warm:
            stem = r["time_utc"].replace(" ", "_").replace(":", "-")
            ride = rows(bench / "profiles" / (stem + ".csv"))
            if [int(f["frame"]) for f in ride] != list(range(1, int(r["frames"]) + 1)):
                raise ValueError(f"{name}: incomplete frame sequence")
            rides.append(ride)
        lead = copy_lead(log, warm)
        if ZONES[-1] not in gpu or abs(lead["ms"] - gpu[ZONES[-1]]) > .001:
            raise ValueError(f"{name}: copy wait reports disagree with GPU coverage")
        results[name] = dict(summarize(rides), gpu_ms={k: gpu.get(k) for k in ZONES},
                             copy=copy_windows(log, warm), lead=lead)
    for mode in ("HD1", "HD0"):
        group = [v for k, v in results.items() if k.startswith("Ref10_" + mode)]
        results[mode] = {k: mean(r[k] for r in group) for k in SCORES}
    return results


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archives", type=Path, help="Saved profiles-7c directory")
    print(json.dumps(study(parser.parse_args().archives), indent=2, allow_nan=False))
