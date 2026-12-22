"""Replay recorded Apple Silicon allocation controls without running the engine."""
from pathlib import Path
import unittest

from retained_mac import SOURCES
import native
import viewport
import viewport_alloc


def read(revision, repeat):
    file = Path(__file__).parent / "results" / f"mac-viewport-alloc-{revision[:7]}-{repeat}.txt"
    report = file.read_text()
    viewport_alloc.parse(report)
    lines = report.splitlines()
    if not lines[0].startswith(f"# revision={revision} tree=clean ") or not lines[1].startswith("# Darwin arm64 "):
        raise ValueError("Unrecognized target")
    return lines[1:]


class RecordedPairs(unittest.TestCase):
    def test_fresh_and_retained_reports(self):
        base = Path(__file__).parent / "results"
        reference = "258b29dc6c6c9a90577195e3be196e5885a63ea9"
        for repeat in ("a", "b"):
            data = base / f"mac-native-{reference[:7]}-{repeat}.txt"
            self.assertEqual(len(native.check_report(data.read_text(), reference)), 6)
            for revision in SOURCES.values():
                timed = (base / f"mac-viewport-{revision[:7]}-{repeat}.txt").read_text()
                self.assertTrue(timed.startswith(f"# revision={revision} tree=clean "))
                self.assertTrue(timed.splitlines()[1].startswith("# Darwin arm64 "))
                self.assertEqual(len(viewport.parse(timed)), 6)

    def test_same_work_and_fewer_layout_requests(self):
        before, after = SOURCES.values()
        baseline = read(before, "a")
        candidate = read(after, "a")
        # Include warm-ups and both process orders. Keep machine and input
        # headers identical. Timing cannot be inferred from these counters.
        self.assertEqual(baseline, read(before, "b"))
        self.assertEqual(candidate, read(after, "b"))
        observed = 0
        for first, second in zip(baseline, candidate):
            if first.startswith("#"):
                self.assertEqual(first, second)
                continue
            left, right = first.split(","), second.split(",")
            self.assertEqual(left[:5], right[:5])
            self.assertEqual(left[7:], right[7:])
            self.assertLess(int(right[5]), int(left[5]))
            self.assertLess(int(right[6]), int(left[6]))
            observed += 1
        self.assertEqual(observed, 618)


if __name__ == "__main__":
    unittest.main()
