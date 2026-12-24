"""Portable controls for the load receipt and its samples."""
import unittest

import load

FULL = [("Browser", 9), ("Launcher", 9), ("Broker", 9), ("Raster", 50)] + [("Controlled", 5)] * 8


class Load(unittest.TestCase):
    def test_accepts_only_a_full_and_bounded_run(self):
        self.assertEqual(load.judge(0, load.RECEIPT, [[], FULL]), 117)
        over = FULL[:-1] + [("Controlled", load.PEAK + 1)]
        for code, output, samples in (
                (1, load.RECEIPT, [FULL]), (0, "", [FULL]), (0, load.RECEIPT, []),
                (0, load.RECEIPT, [FULL[:-1]]), (0, load.RECEIPT, [FULL + [("Controlled", 1)]]),
                (0, load.RECEIPT, [FULL + [("Raster", 1)]]), (0, load.RECEIPT, [over])):
            with self.assertRaises(ValueError):
                load.judge(code, output, samples)

    def test_finds_only_this_bundle_and_its_workers(self):
        text = """  10     1 S     2048 /private/tmp/a/Browser.app/Contents/XPCServices/Broker.xpc/Broker
  11    10 S+    1024 Controlled
  12     1 S     4096 /private/tmp/b/Browser.app/Contents/MacOS/Browser
  13    12 S     1024 Raster
  14    10 Z        0 (Controlled)
"""
        self.assertEqual(load.parse("/private/tmp/a/Browser.app", text),
                         [("Broker", 2 << 20), ("Controlled", 1 << 20)])


if __name__ == "__main__":
    unittest.main()
