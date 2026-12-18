"""Run with python -m unittest discover -s tools -p test_compare_rides.py."""

from contextlib import redirect_stdout
import io
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from compare_rides import analyze, describe_run, profile_summary


def report(second, frames, ms, extra=""):
    return (
        f"2026-12-15T10:00:{second:02d}Z INFO the card's time by what ran (LARP_CARD_TIMES), "
        f"per frame over {frames} frames: graphics queue {ms} ms in 2 kinds, "
        "compute queue 0.00 ms in 0 kinds, 0.0 marks not taken (list full); "
        f"the heaviest as ms a frame (stretches a frame, the longest stretch in ms): "
        f"between lists 1.000 (2.0, 3.000){extra}; the draws of all pipelines\n"
    )


class Comparison(unittest.TestCase):
    def test_pieces_separates_wait_microseconds_and_nested_nanoseconds(self):
        base = dict(MipOps="0", PiecesTakeLockUs="0", PiecesRoomWaits="0", PiecesRoomTimeouts="0")
        for key in ("HoldMake", "HoldRelease", "HoldUpload", "HoldPublish", "HoldFill",
                    "HoldAccess", "HoldTake", "NewBuffer", "SparseSpan", "Invalidate"):
            base[f"Pieces{key}Ns"] = "0"
        busy = dict(base, PiecesTakeLockUs="1000", PiecesHoldMakeNs="2500000",
                    PiecesNewBufferNs="1000000", PiecesRoomWaits="2", PiecesRoomTimeouts="1")
        out = io.StringIO()
        with redirect_stdout(out):
            profile_summary([base, busy], [], "pieces")
        self.assertIn("frames >=1 ms 1 of 2", out.getvalue())
        self.assertIn("'p99': 1.0", out.getvalue())
        self.assertIn("'PiecesRoomTimeouts': 1", out.getvalue())
        self.assertIn("all mean mutex hold ms/frame {'Make': 1.25", out.getvalue())
        self.assertIn("wait >=1 ms mean mutex hold ms/frame {'Make': 2.5", out.getvalue())
        self.assertIn("nested work ms/frame (overlaps holds) {'NewBuffer': 1.0", out.getvalue())
        self.assertNotIn("Full profile command totals", out.getvalue())

    def test_pieces_rejects_old_profiles_instead_of_reporting_zero_holds(self):
        with self.assertRaisesRegex(ValueError, "Missing pieces mutex counters"):
            profile_summary([{"PiecesTakeLockUs": "1234"}], [], "pieces")

    def test_burst_uses_actual_frames_and_counts_commands_only_in_full_mode(self):
        frames = [dict(second=str(s), frame_ms=str(ms), MipOps=str(n), TitleBatches="5", ConstantCopies="0")
                  for s, ms, n in [(25, 50, 10), (26, 42, 30), (26, 43, 60), (31, 40, 3), (32, 50, 10)]]
        for mode in ("heap", "1"):
            out = io.StringIO()
            with self.subTest(mode=mode), redirect_stdout(out):
                profile_summary(frames, [], mode)
                self.assertIn("seconds 26-31 3 frames, mean mip ops 31", out.getvalue())
                self.assertIn("seconds 26-31 >=42 ms 2 frames, mean mip ops 45", out.getvalue())
                self.assertEqual("'TitleBatches': 25" in out.getvalue(), mode == "1")

    def test_play_cap_and_reference_are_distinct_on_the_same_route(self):
        for rate, override, capped in (("30", {}, True), ("60", {}, False),
                                       ("60", {"LARP_FRAME_RATE": "30"}, True)):
            out = io.StringIO()
            with self.subTest(rate=rate, override=override), redirect_stdout(out):
                describe_run("1", "frame_rate = " + rate, override, [{"average_fps": "29.98"}])
                self.assertIn("Route 1 | frame_rate=" + rate, out.getvalue())
                self.assertEqual("30 FPS cap" in out.getvalue(), capped)

    def setUp(self):
        tmp = TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        (self.root / "settings").mkdir()
        self.stem = "2026-12-15_10-00-25"
        (self.root / "settings" / (self.stem + ".ini")).write_text(
            "[settings]\nresolution = 1920x1080\n[switches]\nLARP_CARD_TIMES = 1\n"
        )
        (self.root / "results.csv").write_text(
            "time_utc,seconds,frames,average_fps,low_1_fps,low_01_fps,median_ms,p99_ms,route\n"
            "2026-12-15 09:00:01,12,9,20,10,5,50,70,1\n"
            "2026-12-15 10:00:25,12,450,37.5,20,15,27,40,all\n"
        )
        self.log = self.root / "play.log"
        self.text = (
            "benchmark: the ride starts route=1\n"
            + report(10, 100, 5)
            + report(15, 200, 50)  # starts outside the ride
            + report(20, 100, 10, "; compute abc 3.000 (1.0, 3.000)")
            + report(25, 300, 20)
            + "2026-12-15T10:00:26.01Z INFO frames=450 camera_off_most=0.0\n"
        )

    def read(self, text):
        self.log.write_text(text)
        with redirect_stdout(io.StringIO()):
            return analyze(self.root, 0)

    def test_frame_weighted_complete_windows_only(self):
        config, zones, _, _ = self.read(self.text)
        self.assertEqual(config, {((), "1", "resolution = 1920x1080")})
        self.assertEqual(zones["graphics queue"], 17.5)
        self.assertNotIn("compute abc", zones)

    def test_curve(self):
        (self.root / "curves").mkdir()
        curve = self.root / "curves" / (self.stem + ".csv")
        curve.write_text("second,fps,longest_ms\n1,31,42.3\n2,36,38.7\n")
        self.assertEqual(self.read(self.text)[3], [31, 36])
        curve.write_text("second,fps,longest_ms\n2,36,38.7\n")
        with self.assertRaisesRegex(ValueError, "Incomplete curve"):
            self.read(self.text)

    def test_rejects_unusable_samples(self):
        for old, new in (("frames=450", "frames=449"), ("most=0.0", "most=5000"),
                         ("0.0 marks", "1.0 marks"), ("10:00:26", "10:01:26")):
            with self.subTest(change=new), self.assertRaises(ValueError):
                self.read(self.text.replace(old, new))

    def test_refusals_use_only_total_deltas_across_logged_windows(self):
        self.log.write_text(self.text + "streaming refusals breakdown refused_total_delta=9 budget_map=9\n"
                            + "streaming refusals breakdown refused_total_delta=1 rolled_back_maps=1\n"
                            + "card memory summary refused=100\n")
        out = io.StringIO()
        with redirect_stdout(out):
            analyze(self.root, 0)
        self.assertIn("10 total in 2 logged windows, peak 9", out.getvalue())

    def test_headroom_uses_concurrent_usage_and_system_budget(self):
        self.log.write_text(self.text + "card memory summary card_mb=9000 peak_card_mb=9900 system_budget_mb=10000\n"
                            + "card memory summary card_mb=8500 peak_card_mb=9900 system_budget_mb=8600\n"
                            + "card memory summary card_mb=7100 system_budget_mb=0\n")
        out = io.StringIO()
        with redirect_stdout(out):
            analyze(self.root, 0)
        self.assertIn("headroom: 100 MiB across 2 session samples", out.getvalue())
        with self.log.open("a") as log:
            log.write("streaming refusals breakdown card_mb=8750 dxgi_budget_mb=8600\n")
        out = io.StringIO()
        with redirect_stdout(out):
            analyze(self.root, 0)
        self.assertIn("headroom: -150 MiB across 3 session samples", out.getvalue())

    def test_rejects_partial_profile(self):
        (self.root / "profiles").mkdir()
        (self.root / "profiles" / (self.stem + ".csv")).write_text("frame_ms\n30\n")
        with self.assertRaisesRegex(ValueError, "Partial profile"):
            self.read(self.text)
