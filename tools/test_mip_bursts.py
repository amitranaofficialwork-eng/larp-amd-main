import contextlib
import csv
import io
from pathlib import Path
import tempfile
import unittest

import mip_bursts


class ProfileTests(unittest.TestCase):
    def test_scratch_counts_compare_the_same_number_of_dispatches(self):
        rows = [dict(MipDetiles=3, MipScratchTransitions=6),
                dict(MipDetiles=1, MipScratchTransitions=3)]
        self.assertEqual(mip_bursts.scratch_summary(rows),
                         "detiles=4 scratch_transitions=9 unbatched=12 saved=25.00%")
        self.assertIn("unavailable", mip_bursts.scratch_summary([dict(MipDetiles=1)]))
        self.assertIn("n/a", mip_bursts.scratch_summary([dict(MipDetiles=0, MipScratchTransitions=0)]))

    def test_match_is_nearest_eligible_neighbor(self):
        slow = dict(frame_ms=42, second=9, MipOps=100)
        distant = dict(frame_ms=32, second=11, MipOps=100)
        outside = dict(frame_ms=32, second=9, MipOps=116)
        neighbor = dict(frame_ms=32, second=8, MipOps=85)
        self.assertEqual(list(mip_bursts.matched_pairs([slow, distant, outside], 42)), [])
        self.assertEqual(list(mip_bursts.matched_pairs([slow, distant, outside, neighbor], 42)),
                         [(slow, neighbor)])

    def test_inclusive_thresholds_and_timer_units(self):
        rows = [dict.fromkeys(mip_bursts.FIELDS, 0) for _ in range(2)]
        rows[0].update(frame_ms=42, MipOps=346, MipEncodeUs=1789)
        rows[1].update(frame_ms=41.99, MipOps=345)
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            mip_bursts.report("ride", rows, 346, 42)
        high, other, slow, faster = csv.reader(out.getvalue().splitlines())
        self.assertEqual(high[2:5], ["1", "1", "100.000"])
        self.assertEqual(high[8], "1.7890")
        self.assertEqual(high[2:], slow[2:])
        self.assertEqual(other[2:], faster[2:])

    def test_empty_groups_have_no_mean(self):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            mip_bursts.report("ride", [dict.fromkeys(mip_bursts.FIELDS, 1)], 346, 42)
        high, other, slow, _ = csv.reader(out.getvalue().splitlines())
        self.assertEqual(len(high), len(other))
        self.assertEqual(slow[2:6], ["0", "0", "", ""])

    def test_reject_incomplete_or_disabled_profiles(self):
        with tempfile.TemporaryDirectory() as root:
            path = Path(root) / "ride.csv"
            for last, ops in [(3, 1), (2, 0), (2, "nan")]:
                with path.open("w", newline="") as stream:
                    writer = csv.DictWriter(stream, ["frame", "second", *mip_bursts.FIELDS])
                    writer.writeheader()
                    for frame in (1, last):
                        writer.writerow(dict(dict.fromkeys(mip_bursts.FIELDS, 1),
                                             frame=frame, second=1, MipOps=ops))
                with self.assertRaises(ValueError):
                    mip_bursts.read_ride(path)

    def test_split_breakdown_and_mix_matching(self):
        base = {k: 0 for k in set(mip_bursts.FIELDS) | set(mip_bursts.OPTIONAL_INT_FIELDS)}
        slow = {**base, "frame_ms": 48.0, "second": 28, "MipOps": 200, "MipUploadOps": 50,
                "MipGpuUploadOps": 140, "MipCopyOps": 10, "MipCopyRegions": 220,
                "MipUploadBytes": 4 * 1024 * 1024, "MipGpuUploadBytes": 16 * 1024 * 1024,
                "MipCopyBytes": 2 * 1024 * 1024, "MipDetileRecordUs": 900,
                "MipCopyRecordUs": 600, "MipBarrierRecordUs": 250, "MipSubmitUs": 400,
                "MipEncodeUs": 1800}
        # Wrong mix (huge byte mismatch despite same MipOps) should be skipped by mix matcher.
        wrong_mix = {**slow, "frame_ms": 30.0, "MipUploadBytes": 1024, "MipGpuUploadBytes": 1024,
                     "MipCopyBytes": 1024}
        good_mix = {**slow, "frame_ms": 31.0, "MipGpuUploadBytes": 15 * 1024 * 1024}
        rows = [slow, wrong_mix, good_mix]
        self.assertEqual(mip_bursts.matched_pairs_by_mix(rows, 42).__next__(), (slow, good_mix))
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            mip_bursts.report_split("ride", rows, 42, 100, [(slow, good_mix)], [(slow, good_mix)])
        lines = out.getvalue().splitlines()
        self.assertEqual(len(lines), 8)
        self.assertIn("4.0000", lines[-1])  # 4 MiB upload mean
        self.assertIn("0.9000", lines[-1])  # 0.9000 ms detile_record_ms


if __name__ == "__main__":
    unittest.main()
