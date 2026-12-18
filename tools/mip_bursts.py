"""Report mip traffic and slow frames in explicitly selected full-profile rides."""

import argparse
import csv
import math
from pathlib import Path
from statistics import fmean, quantiles


FIELDS = ("frame_ms", "MipOps", "MipDetiles", "MipEncodeUs", "TextureStageUs",
          "PrepUs", "QueueIdleUs", "PipelineWaitUs")

OPTIONAL_INT_FIELDS = (
    "MipOpenUs", "MipResolveUs", "MipEncodeUs", "MipDetileRecordUs",
    "MipCopyRecordUs", "MipBarrierRecordUs", "MipSubmitUs", "MipRecordUs",
    "MipPrepareUs", "MipSlotsUs", "MipUploadOps", "MipGpuUploadOps",
    "MipCopyOps", "MipCopyRegions", "MipUploadBytes", "MipGpuUploadBytes",
    "MipCopyBytes", "MipUniqueUploads", "MipTextures", "MipTransitions",
    "MipScratchTransitions", "MipReadPoolMisses", "MipDetileScratchMisses",
    "MipDetileUploadMisses",
)

SPLIT_FIELDS = (
    "frame_ms", "MipOps", "MipUploadOps", "MipGpuUploadOps", "MipCopyOps",
    "MipCopyRegions", "MipUploadBytes", "MipGpuUploadBytes", "MipCopyBytes",
    "MipUniqueUploads", "MipTextures", "MipTransitions", "MipDetileRecordUs",
    "MipCopyRecordUs", "MipBarrierRecordUs", "MipSubmitUs", "MipEncodeUs",
    "MipPrepareUs", "MipSlotsUs", "TextureStageUs", "QueueIdleUs",
    "MipReadPoolMisses", "MipDetileScratchMisses", "MipDetileUploadMisses",
)


def read_ride(path):
    rows = []
    with path.open(encoding="utf-8-sig", newline="") as stream:
        reader = csv.DictReader(stream)
        header = set(reader.fieldnames or ())
        missing = set(("frame", "second", *FIELDS)) - header
        if missing:
            raise ValueError(f"{path}: missing {sorted(missing)}")
        opt_cols = [k for k in OPTIONAL_INT_FIELDS if k in header and k not in FIELDS]
        for index, row in enumerate(reader, 1):
            values = {k: float(row[k]) for k in FIELDS}
            for k in opt_cols:
                values[k] = int(row[k])
            values["second"] = int(row["second"])
            if int(row["frame"]) != index or not all(
                math.isfinite(x) and x >= 0 for x in values.values()
            ):
                raise ValueError(f"{path}: invalid or missing frame at {index}")
            rows.append(values)
    if len(rows) < 2 or not any(r["MipOps"] for r in rows):
        raise ValueError(f"{path}: no usable mip profile")
    return rows


def scratch_summary(rows):
    """Compare the recorded count with the original three transitions per dispatch."""
    if not rows or "MipScratchTransitions" not in rows[0]:
        return "scratch transitions unavailable"
    detiles = sum(int(r["MipDetiles"]) for r in rows)
    transitions = sum(r["MipScratchTransitions"] for r in rows)
    baseline = 3 * detiles
    saved = f"{100 * (baseline - transitions) / baseline:.2f}%" if baseline else "n/a"
    return f"detiles={detiles} scratch_transitions={transitions} unbatched={baseline} saved={saved}"


def matched_pairs(rows, slow_ms):
    """Match within one ride, with replacement. Break equal-distance ties by frame order."""
    faster = [r for r in rows if r["frame_ms"] < slow_ms]
    for r in rows:
        if r["frame_ms"] < slow_ms:
            continue
        candidates = (x for x in faster if abs(x["second"] - r["second"]) <= 1
                      and abs(x["MipOps"] - r["MipOps"]) <= 0.15 * r["MipOps"])
        match = min(candidates, key=lambda x: abs(x["MipOps"] - r["MipOps"]), default=None)
        if match is not None:
            yield r, match


def matched_pairs_by_mix(rows, slow_ms):
    """Match slow frames to faster neighbors within +-1s, <=15% MipOps, and similar byte/copy mix."""
    faster = [r for r in rows if r["frame_ms"] < slow_ms]
    for r in rows:
        if r["frame_ms"] < slow_ms:
            continue
        total_b = r.get("MipUploadBytes", 0) + r.get("MipGpuUploadBytes", 0) + r.get("MipCopyBytes", 0)
        candidates = []
        for x in faster:
            if abs(x["second"] - r["second"]) > 1 or abs(x["MipOps"] - r["MipOps"]) > 0.15 * r["MipOps"]:
                continue
            x_b = x.get("MipUploadBytes", 0) + x.get("MipGpuUploadBytes", 0) + x.get("MipCopyBytes", 0)
            if total_b > 0 and abs(x_b - total_b) > 0.35 * total_b:
                continue
            op_diff = (abs(x.get("MipUploadOps", 0) - r.get("MipUploadOps", 0))
                       + abs(x.get("MipGpuUploadOps", 0) - r.get("MipGpuUploadOps", 0))
                       + abs(x.get("MipCopyOps", 0) - r.get("MipCopyOps", 0)))
            byte_diff = abs(x_b - total_b) / max(1, total_b)
            candidates.append(((abs(x["MipOps"] - r["MipOps"]), op_diff, byte_diff), x))
        if candidates:
            yield r, min(candidates, key=lambda pair: pair[0])[1]


def split_header():
    def fmt(k):
        if k.endswith("Us"):
            return k.removesuffix("Us") + "_ms"
        if k.endswith("Bytes"):
            return k.removesuffix("Bytes") + "_MB"
        return k
    return "ride,group,frames,slow_frames,slow_pct," + ",".join(fmt(k) for k in SPLIT_FIELDS)


def report_split(label, rows, slow_ms, threshold, pairs=None, mix_pairs=None):
    missing = [k for k in SPLIT_FIELDS if rows and k not in rows[0]]
    if missing:
        print(f"# {label} split unavailable (missing {missing[0]})")
        return

    def show(name, group):
        count = len(group)
        if not count:
            print(f"{label},{name},0,0," + "," * len(SPLIT_FIELDS))
            return
        slow = sum(r["frame_ms"] >= slow_ms for r in group)
        vals = []
        for k in SPLIT_FIELDS:
            m = fmean(r[k] for r in group)
            if k.endswith("Us"):
                m /= 1000.0
            elif k.endswith("Bytes"):
                m /= 1024.0 * 1024.0
            vals.append(f"{m:.4f}")
        print(f"{label},{name},{count},{slow},{100 * slow / count:.3f}," + ",".join(vals))

    show("high", [r for r in rows if r["MipOps"] >= threshold])
    show("other", [r for r in rows if r["MipOps"] < threshold])
    show("slow", [r for r in rows if r["frame_ms"] >= slow_ms])
    show("faster", [r for r in rows if r["frame_ms"] < slow_ms])
    if pairs is not None:
        show("matched_slow", [p[0] for p in pairs])
        show("matched_faster", [p[1] for p in pairs])
    if mix_pairs is not None:
        show("mix_slow", [p[0] for p in mix_pairs])
        show("mix_faster", [p[1] for p in mix_pairs])


def report(label, rows, threshold, slow_ms, pairs=None):
    def show(name, group):
        count = len(group)
        if not count:
            print(f"{label},{name},0,0," + "," * len(FIELDS))
            return
        slow = sum(r["frame_ms"] >= slow_ms for r in group)
        means = [fmean(r[k] for r in group) / (1000 if k.endswith("Us") else 1)
                 for k in FIELDS]
        print(f"{label},{name},{count},{slow},{100 * slow / count:.3f},"
              + ",".join(f"{v:.4f}" for v in means))

    show("high", [r for r in rows if r["MipOps"] >= threshold])
    show("other", [r for r in rows if r["MipOps"] < threshold])
    show("slow", [r for r in rows if r["frame_ms"] >= slow_ms])
    show("faster", [r for r in rows if r["frame_ms"] < slow_ms])
    if pairs is not None:
        show("matched_slow", [p[0] for p in pairs])
        show("matched_faster", [p[1] for p in pairs])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("profiles", type=Path, nargs="+",
                        help="Explicit warm CSVs, first ride sets the default cutoff")
    parser.add_argument("--ops", type=int, help="Fixed high-traffic threshold, inclusive")
    parser.add_argument("--slow-ms", type=float, default=42)
    parser.add_argument("--scratch", action="store_true",
                        help="Show scratch transitions per ride for profiles from 8.3 onward")
    parser.add_argument("--split", action="store_true",
                        help="Show 9A mip encode breakdown, byte volumes, and mix-matched frames")
    args = parser.parse_args()
    if not args.slow_ms > 0 or not math.isfinite(args.slow_ms) or (
        args.ops is not None and args.ops <= 0
    ):
        parser.error("thresholds must be positive and finite")
    if len({p.stem for p in args.profiles}) != len(args.profiles):
        parser.error("duplicate ride timestamp, check for copied historical profiles")
    rides = [(p.stem, read_ride(p)) for p in args.profiles]
    if args.scratch:
        for label, rows in rides:
            print(f"# {label} {scratch_summary(rows)}")
    threshold = args.ops
    if threshold is None:
        threshold = max(1, math.ceil(quantiles(
            [r["MipOps"] for r in rides[0][1]], n=10, method="inclusive"
        )[-1]))
    print(f"# high if MipOps >= {threshold}, slow if frame_ms >= {args.slow_ms:g}")
    print("ride,group,frames,slow_frames,slow_pct,"
          + ",".join(k.removesuffix("Us") + "_ms" if k.endswith("Us") else k
                     for k in FIELDS))
    combined_pairs = []
    for label, rows in rides:
        pairs = list(matched_pairs(rows, args.slow_ms))
        report(label, rows, threshold, args.slow_ms, pairs)
        combined_pairs.extend(pairs)
    if len(rides) > 1:
        report("combined", [r for _, rows in rides for r in rows], threshold, args.slow_ms,
               combined_pairs)
    if args.split:
        print()
        print(split_header())
        all_rows = []
        all_pairs = []
        all_mix = []
        for label, rows in rides:
            pairs = list(matched_pairs(rows, args.slow_ms))
            mix = list(matched_pairs_by_mix(rows, args.slow_ms))
            report_split(label, rows, args.slow_ms, threshold, pairs, mix)
            all_rows.extend(rows)
            all_pairs.extend(pairs)
            all_mix.extend(mix)
        if len(rides) > 1 and all_rows and all(k in all_rows[0] for k in SPLIT_FIELDS):
            report_split("combined", all_rows, args.slow_ms, threshold, all_pairs, all_mix)


if __name__ == "__main__":
    main()
