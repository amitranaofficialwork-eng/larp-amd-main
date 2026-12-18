import unittest

from pass11_offline import METRICS, SESSIONS, copy_lead, copy_windows, pairs, summarize


def frame(ms, second=1, heap=0, regions=0, wait=0, hosts=1):
    row = dict.fromkeys(METRICS, 0)
    row.update(frame_ms=ms, second=second, HeapCopyBytes=heap, MipCopyRegions=regions,
               PipelineWaitUs=wait, HostFrames=hosts, FullGlobals=0, SyncWaits=0, EventUploads=0)
    return row


class Pass11Tests(unittest.TestCase):
    def test_only_completed_sessions(self):
        self.assertNotIn("Diag10_TakeSplit", SESSIONS)
        self.assertEqual(len(SESSIONS), 11)

    def test_same_ride_second_and_single_present(self):
        frames = [frame(42), frame(31, second=2), frame(32, wait=1), frame(34, hosts=2)]
        result = summarize([frames, [frame(28), frame(50, wait=1)]])
        self.assertEqual(result["eligible_slow"], 1)
        self.assertEqual(result["matched"], 0)
        self.assertIsNone(result["delta"])

    def test_nearest_first_no_reuse(self):
        ride = [frame(45, regions=30), frame(42, regions=11), frame(41, regions=10)]
        self.assertEqual(list(pairs(ride)), [(ride[1], ride[2])])
        self.assertEqual(summarize([ride])["delta"]["frame_ms"], 1)

    def test_both_tolerances_required(self):
        self.assertFalse(list(pairs([frame(42), frame(35, heap=(2 << 20) + 1), frame(34, regions=33)])))
        self.assertTrue(list(pairs([frame(42, heap=20 << 20, regions=200),
                                    frame(35, heap=24 << 20, regions=240)])))

    def test_copy_reports_exclude_lead_in_and_partial_windows(self):
        def line(t, msg):
            return f"2026-12-17T10:00:{t:02d}Z INFO {msg}\n"

        def report(t):
            return line(t, f"the copy queue per frame (LARP_CARD_TIMES): {t}.0 lists, 5.0 fence signals; "
                        "host submissions put behind it 3.0, of them 2.0 it had not reached")

        end = "camera_off_most=0"
        log = (line(5, end) + report(9) + report(11) + report(12) + line(15, end)
               + report(22) + report(24) + line(25, end))
        data = copy_windows(log, [{"seconds": "5"}] * 2)
        self.assertEqual(data["windows"], 2)
        self.assertEqual(data["lists"], 18)
        self.assertEqual(data["waits"], 2)
        with self.assertRaises(ValueError):
            copy_windows(log.replace("fence signals", "unknown"), [{"seconds": "5"}] * 2)

    def test_short_lead_is_frame_weighted_and_requires_coverage(self):
        def report(t, frames, ms):
            return (f"2026-12-17T10:00:{t}Z the time submissions stood sent and not begun "
                    f"(LARP_CARD_TIMES), per frame over {frames} frames, by the waits: "
                    f"behind a wait for the copy queue {ms} ms in 8.0 stretches, of them "
                    "0.5 ms in 1.0 before a submission sent under 1 ms before the list\n")

        log = ("2026-12-17T10:00:05Z camera_off_most=0\n" + report(10, 5, 6) +
               report(11, 10, 1) + report(12, 30, 2) +
               "2026-12-17T10:00:15Z camera_off_most=0\n2026-12-17T10:00:25Z camera_off_most=0\n")
        warm = [{"seconds": "5"}] * 2
        data = copy_lead(log, warm)
        self.assertEqual(data["frames"], 40)
        self.assertEqual(data["ms"], 1.75)
        self.assertEqual(data["short_ms"], .5)
        with self.assertRaises(ValueError):
            copy_lead(log.replace("2 ms in 8", "missing"), warm)
