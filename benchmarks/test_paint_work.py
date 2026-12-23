"""Verify Linux and Apple paired summaries and Darwin counter extraction."""
from pathlib import Path
from statistics import median
import runpy
import unittest

ROOT = Path(__file__).parent
runner = runpy.run_path(ROOT / "paint-work.py")


class PaintRunner(unittest.TestCase):
    def test_recorded_apple_observations(self):
        self.check_reports("apple-paint", "bytes", 184)

    def test_apple_frame_viewport_observations(self):
        self.check_reports("apple-viewport", "bytes", 184)

    def test_frame_viewport_observations(self):
        self.check_reports("paint-index", "KiB", 178)

    def check_reports(self, prefix, unit, lines):
        # Match input and scene counts to the original Linux study before
        # deriving latency summaries for either platform.
        fixtures = (ROOT / "results/paint-work-a.txt").read_text().splitlines()
        reference = [line for line in fixtures if line.startswith(("# equal", "# workload"))]
        for report in (f"{prefix}-a.txt", f"{prefix}-b.txt"):
            data = (ROOT / "results" / report).read_text().splitlines()
            self.assertEqual([s for s in data if s.startswith(("# equal", "# workload"))], reference)
            self.assertEqual(data[-1], "# complete")
            self.assertEqual(len(data), lines)
            for name in runner["CASES"]:
                start, = [i for i, s in enumerate(data) if s.startswith(f"# workload {name} ")]
                measurements = []
                for i in range(-3, 20):
                    row = data[start + 4 + i].split()
                    self.assertEqual(row[:3], [name, str(i), str(i % 2)])
                    intervals = tuple(map(int, row[3:]))
                    self.assertEqual(len(intervals), 4)
                    self.assertGreater(min(intervals), 0)
                    if i >= 0:
                        measurements.append(intervals)
                self.assertRegex(data[start + 24], rf"^# peak_{unit} [1-9]\d* [1-9]\d*$")
                for column, stage in enumerate(("scroll", "repaint")):
                    summary = data[start + 25 + column].split()
                    self.assertEqual(summary[:3], ["#", "summary", stage])
                    expected = []
                    for values in [[r[column] for r in measurements],
                                   [r[column + 2] for r in measurements],
                                   [r[column + 2] - r[column] for r in measurements]]:
                        center = median(values)
                        expected.extend([center, median(abs(v - center) for v in values)])
                    self.assertEqual(list(map(float, summary[3:])), expected)

    def test_counter_requires_one_positive_peak(self):
        row = "    8192  maximum resident set size\n"
        peak = runner["darwin_peak"]
        self.assertEqual(peak("0.3 real\n" + row), 8192)
        for example in ["", row * 2, row.replace("8192", "0"), row.strip() + " extra", "bad\n"]:
            with self.assertRaises(ValueError):
                peak(example)

    def test_subtract_before_reporting(self):
        # The median of differences need not equal the difference of medians.
        base = [10, 50, 100]
        current = [70, 49, 60]
        self.assertEqual(runner["summary"]([b - a for a, b in zip(base, current)]), (-1, 39))


if __name__ == "__main__":
    unittest.main()
