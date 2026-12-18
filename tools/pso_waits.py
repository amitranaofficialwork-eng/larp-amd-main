"""Rank full graphics PSO waits and export exact prewarm keys to a new file.

Accept both LARP_PSO_TRACE logs and the compact long-wait records. Count a
multi-thread wait once per PSO per frame, using the longest waiter. Only
explicitly successful trace creations or completed non-compute long waits
are eligible. No cache, game settings or existing output files are edited.
"""
import argparse
from collections import defaultdict
from pathlib import Path
import re

KEY = re.compile(r"\bkey=([0-9a-f]{32})\b")
ANSI = re.compile(r"\x1b\[[0-9;]*m")


def waits(lines, minimum_us=8000):
    graphics, created = set(), set()
    delays = defaultdict(int)
    for line in lines:
        line = ANSI.sub("", line)
        if "PSO demand " not in line and "waited for its pipeline in play" not in line:
            continue
        match = KEY.search(line)
        frame = re.search(r"\bframe=(\d+)", line)
        if not match or not frame:
            continue
        key = match[1]
        if "PSO demand miss" in line and "compute=false" in line:
            graphics.add(key)
        if "PSO demand creation" in line and "success=true" in line:
            created.add(key)
        if "PSO demand wait" in line:
            duration = re.search(r"\bwait_us=(\d+)", line)
            factor = 1
        elif ("waited for its pipeline in play" in line and "compute=false" in line
              and "success=false" not in line):
            duration = re.search(r"\bms=(\d+)", line)
            factor = 1000
            graphics.add(key)
            created.add(key)
        else:
            continue
        if duration and int(duration[1]) * factor >= minimum_us:
            event = (key, int(frame[1]))
            delays[event] = max(delays[event], int(duration[1]) * factor)
    return {event: us for event, us in delays.items() if event[0] in graphics & created}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("logs", nargs="+", type=Path)
    parser.add_argument("--export", type=Path, help="New text file for the bounded slow PSO history")
    args = parser.parse_args()
    if len({p.resolve() for p in args.logs}) != len(args.logs):
        parser.error("duplicate log path")
    peaks = defaultdict(int)
    print("log,frame,key,max_wait_us")
    for path in args.logs:
        with path.open(encoding="utf-8", errors="replace") as stream:
            events = waits(stream)
        for (key, frame), us in events.items():
            peaks[key] = max(peaks[key], us)
            print(f"{path.parent.parent.name},{frame},{key},{us}")
    if args.export:
        if not peaks:
            parser.error("no eligible slow graphics PSOs")
        keys = sorted(peaks, key=lambda key: (-peaks[key], key))[:128]
        with args.export.open("x", encoding="ascii", newline="\n") as stream:
            stream.writelines(key + "\n" for key in keys)


if __name__ == "__main__":
    main()
