"""Check the retained style measurements independently of runtime speed."""
from pathlib import Path
import unittest

import test_paint_work
from cascade import CASES

ROOT = Path(__file__).with_name("results")


class CascadeReports(unittest.TestCase):
    def test_paired_style_intervals(self):
        # The shared driver records the same three warm-ups and 20 pairs
        # as the paint study. Check both captures against the first inputs.
        test_paint_work.PaintRunner().check_reports(
            "cascade", "KiB", 4 + 29 * len(CASES), CASES, ("wide", "narrow"), "cascade-a.txt"
        )
        rows = (ROOT / "cascade-a.txt").read_text().splitlines()
        workloads = [line for line in rows if line.startswith("# workload ")]
        streams = [line for line in rows if line.startswith("# equal bytes ")]
        for case, header, stream in zip(CASES, workloads, streams, strict=True):
            self.assertTrue(header.startswith(f"# workload {case} "))
            self.assertTrue(header.endswith(" computed=232"))
            self.assertGreater(int(stream.split()[-1]), (1024 + 320) * 480 * 4)

    def test_style_allocations(self):
        rows = (ROOT / "cascade-alloc.txt").read_text().splitlines()[1:]
        cases = [(case, width) for case in CASES for width in (1024, 320)]
        for (case, width), row in zip(cases, rows, strict=True):
            name, size, *counts = row.split()
            self.assertEqual((case, width), (name, int(size)))
            before, requested, after, remaining = map(int, counts)
            self.assertGreater(min(after, remaining), 0)
            if case in ("index", "guide"):
                self.assertEqual((before, requested), (after, remaining))
            else:
                self.assertLess(after, before)
                self.assertLess(remaining, requested)


if __name__ == "__main__":
    unittest.main()
