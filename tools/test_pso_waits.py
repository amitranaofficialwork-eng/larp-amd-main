import unittest

from pso_waits import waits


class WaitTests(unittest.TestCase):
    def test_out_of_order_trace_and_multiple_waiters(self):
        key = "a" * 32
        fields = f" key={key} frame=21 "
        lines = ["PSO demand miss" + fields + "compute=false",
                 "PSO demand wait" + fields + "wait_us=8000",
                 "PSO demand wait" + fields + "wait_us=15823",
                 "PSO demand creation" + fields + "success=true"]
        self.assertEqual(waits(lines), {(key, 21): 15823})
        self.assertFalse(waits(lines[:-1]))
        self.assertFalse(waits([line.replace("compute=false", "compute=true") for line in lines]))

    def test_compact_records_only_accept_long_graphics_waits(self):
        key = "b" * 32
        log = f"waited for its pipeline in play ms=44 key={key} frame=44 compute=false"
        self.assertEqual(waits([log]), {(key, 44): 44000})
        for bad in [log + " success=false", log.replace("ms=44", "ms=7"),
                    log.replace(key, key[:31]), log.replace("compute=false", "compute=true")]:
            self.assertFalse(waits([bad]))

    def test_strips_ansi_sequences_around_fields(self):
        key = "c" * 32
        ansi = (f"\x1b[2m2026-12-17\x1b[0m \x1b[32mINFO\x1b[0m pipeline: a draw or dispatch waited for its pipeline "
                f"in play \x1b[3mms\x1b[2m=\x1b[0m54 \x1b[3mkey\x1b[2m=\x1b[0m{key} "
                f"\x1b[3mframe\x1b[2m=\x1b[0m7847 \x1b[3msuccess\x1b[2m=\x1b[0mtrue "
                f"\x1b[3mcompute\x1b[2m=\x1b[0mfalse")
        self.assertEqual(waits([ansi]), {(key, 7847): 54000})


if __name__ == "__main__":
    unittest.main()
