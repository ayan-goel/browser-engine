"""Portable controls for the load receipt, the counts and the cross-check."""
import unittest

import load

FULL = [("Browser", 9), ("Launcher", 9), ("Broker", 9), ("Raster", 50)] + [("Controlled", 5)] * 8


def counted(*numbers):
    a, b, c, d, e, f = numbers
    return f"{load.RECEIPT}Launch owners counted renderer {a} {b} {c} and broker {d} {e} {f}\n"


class Load(unittest.TestCase):
    def test_only_the_exact_counts_pass(self):
        load.judge(0, counted(*load.EXPECTED), True)
        for index in range(6):
            for change in (-1, 1):
                numbers = list(load.EXPECTED)
                numbers[index] += change
                with self.assertRaises(ValueError):
                    load.judge(0, counted(*numbers), True)
        good = counted(*load.EXPECTED)
        for code, output in ((1, good), (0, ""), (0, load.RECEIPT), (0, good + good),
                             (0, good[len(load.RECEIPT):]), (0, counted(0, 0, 0, 0, 0, 0))):
            with self.assertRaises(ValueError):
                load.judge(code, output, True)

    def test_the_ordinary_build_reports_no_counts(self):
        load.judge(0, load.RECEIPT, False)
        for output in ("", counted(*load.EXPECTED)):
            with self.assertRaises(ValueError):
                load.judge(0, output, False)

    def test_listings_can_only_add_a_failure(self):
        # None of these can vouch for the workers, and none may fail.
        for samples in ([], [[]], [FULL], [FULL[:3]], [FULL[:4], FULL[:3] + FULL[4:]]):
            load.cross_check(samples)
        for extra in (("Controlled", 1), ("Raster", 1), ("Other", 1)):
            with self.assertRaises(ValueError):
                load.cross_check([[], FULL + [extra]])
        with self.assertRaises(ValueError):
            load.cross_check([[("Raster", load.PEAK + 1)]])

    def test_finds_only_this_bundle_and_its_workers(self):
        text = """  10     1 S     2048 /private/tmp/a/Browser.app/Contents/XPCServices/Broker.xpc/Broker
  11    10 S+    1024 Controlled
  12     1 S     4096 /private/tmp/b/Browser.app/Contents/MacOS/Browser
  13    12 S     1024 Raster
  14    10 Z        0 (Controlled)
  15    10 R        0 (Controlled)
  16    10 ?E       0 <defunct>
"""
        self.assertEqual(load.parse("/private/tmp/a/Browser.app", text),
                         [("Broker", 2 << 20), ("Controlled", 1 << 20), ("Controlled", 0)])


if __name__ == "__main__":
    unittest.main()
