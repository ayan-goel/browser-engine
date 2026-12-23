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

    def test_joined_line_observations(self):
        layout = runpy.run_path(ROOT / "line-speed.py")
        for prefix in ("line-speed", "line-replay", "line-demand"):
            self.check_reports(prefix, "KiB", 294, layout["CASES"], layout["STAGES"],
                               "line-speed-a.txt")

    def test_positioned_prefix_observations(self):
        layout = runpy.run_path(ROOT / "line-speed.py")
        for prefix in ("metrics-speed", "metrics-pinned"):
            self.check_reports(prefix, "KiB", 294, layout["CASES"], layout["STAGES"],
                               "line-speed-a.txt")
        self.assertEqual((ROOT / "results/metrics-alloc.txt").read_bytes(),
                         (ROOT / "results/line-alloc.txt").read_bytes())

    def test_styled_setup_observations(self):
        layout = runpy.run_path(ROOT / "line-speed.py")
        for prefix in ("flow-eager", "flow-cost"):
            self.check_reports(prefix, "KiB", 294, layout["CASES"], layout["STAGES"],
                               "line-speed-a.txt")
        self.assertEqual((ROOT / "results/flow-alloc.txt").read_bytes(),
                         (ROOT / "results/metrics-alloc.txt").read_bytes())

    def test_nested_scene_observations(self):
        nested = runpy.run_path(ROOT / "nested-cost.py")
        cases = nested["CASES"]
        self.check_reports("nested", "KiB", 4 + 29 * len(cases), cases,
                           ("wide", "narrow"), "nested-a.txt")
        rows = (ROOT / "results/nested-alloc.txt").read_text().splitlines()[1:]
        expected = [(case, width) for case in cases for width in (1024, 320)]
        for row, (case, width) in zip(rows, expected, strict=True):
            name, size, *counts = row.split()
            self.assertEqual((case, width), (name, int(size)))
            before, size0, after, size1 = map(int, counts)
            self.assertGreater(min(before, size0, after, size1), 0)
            if name in nested["NESTED"]:
                self.assertLess(size1, size0)
            else:
                self.assertEqual((before, size0), (after, size1))

    def test_nested_apple_observations(self):
        cases = runpy.run_path(ROOT / "nested-cost.py")["CASES"]
        self.check_reports("apple-nested", "bytes", 4 + 29 * len(cases), cases,
                           ("wide", "narrow"), "nested-a.txt")
        # Native targets can allocate different byte counts. Compare both
        # revisions per workload so host variation cannot hide changed savings.
        linux, apple = [(ROOT / "results" / f"{name}-alloc.txt").read_text().splitlines()
                        for name in ("nested", "apple-nested")]
        self.assertEqual(linux[0], apple[0])
        for baseline, replay in zip(linux[1:], apple[1:], strict=True):
            a, b = baseline.split(), replay.split()
            self.assertEqual(a[0:3] + a[4:5], b[0:3] + b[4:5])
            self.assertEqual(int(a[3]) - int(a[5]), int(b[3]) - int(b[5]))
            self.assertGreater(min(int(b[3]), int(b[5])), 0)

    def test_nested_guest_observations(self):
        nested = runpy.run_path(ROOT / "nested-cost.py")
        rows = (ROOT / "results/nested-guest.txt").read_text().splitlines()[1:]
        for row, case in zip(rows, (*nested["NESTED"], "index", "guide"), strict=True):
            name, offset, size, fuel0, memory0, bytes0, fuel1, memory1, bytes1 = row.split()
            self.assertEqual(name, case)
            self.assertGreaterEqual(int(size), 46 + 320 * 96 * 4)
            self.assertEqual(int(offset), 2603 if name.startswith("prefix-") else 43)
            self.assertEqual(bytes1, size)
            # A fuel stop returns no frame. Never count it toward byte parity.
            stopped = name in ("inline-128-512", "grid-128-2048")
            self.assertEqual(bytes0, "fuel" if stopped else size)
            for fuel, memory in [(fuel0, memory0), (fuel1, memory1)]:
                self.assertTrue(0 < int(fuel) <= 500_000_000)
                self.assertTrue(0 < int(memory) <= 192 << 20)

    def test_setup_pairs(self):
        for prefix in ("flow-eager-setup", "flow-setup", "flow-repeat"):
            for run in ("a", "b"):
                path = ROOT / "results" / f"{prefix}-{run}.txt"
                lines = iter(path.read_text().splitlines())
                self.assertTrue(next(lines).endswith("(setup ns)"))
                for case in runner["CASES"]:
                    self.assertTrue(next(lines).startswith("# load "))
                    pairs = []
                    for i in range(-3, 20):
                        row = next(lines).split()
                        self.assertEqual(row[:3], [case, str(i), str(i % 2)])
                        times = list(map(int, row[3:]))
                        self.assertEqual(len(times), 4)
                        self.assertGreater(min(times), 0)
                        if i >= 0:
                            pairs.append(times)
                    for j, stage in enumerate(("wide", "narrow")):
                        a, b = [[pair[i] for pair in pairs] for i in (j, j + 2)]
                        delta = [y - x for x, y in zip(a, b, strict=True)]
                        row = next(lines).split()
                        self.assertEqual(row[:3], ["#", "summary", stage])
                        expected = [v for data in (a, b, delta) for v in runner["summary"](data)]
                        self.assertEqual(list(map(float, row[3:])), expected)
                self.assertEqual(list(lines), ["# complete"])

    def test_setup_requires_both_widths_for_every_reference_and_pair(self):
        samples = runpy.run_path(ROOT / "flow-setup.py")["samples"]
        rows = ["1024 1 3", "320 2 4"] * 25
        self.assertEqual(samples(rows), [(1, 2)] * 23)
        for bad in [rows[1:], rows[::-1], rows * 2,
                    ["1024 0 1", *rows[1:]], ["1024 4 4", *rows[1:]]]:
            with self.assertRaises(ValueError):
                samples(bad)

    def test_apple_layout_setup(self):
        layout = runpy.run_path(ROOT / "line-speed.py")
        self.check_reports("apple-flow", "bytes", 300, layout["CASES"], layout["STAGES"],
                           "flow-cost-a.txt")
        self.assertEqual((ROOT / "results/apple-flow-alloc.txt").read_bytes(),
                         (ROOT / "results/flow-alloc.txt").read_bytes())

    def test_apple_positioned_prefixes(self):
        layout = runpy.run_path(ROOT / "line-speed.py")
        self.check_reports("apple-metrics", "bytes", 300, layout["CASES"], layout["STAGES"],
                           "line-speed-a.txt")
        self.assertEqual((ROOT / "results/apple-metrics-alloc.txt").read_bytes(),
                         (ROOT / "results/metrics-alloc.txt").read_bytes())

    def test_apple_line_observations(self):
        layout = runpy.run_path(ROOT / "line-speed.py")
        self.check_reports("apple-line", "bytes", 300, layout["CASES"], layout["STAGES"],
                           "line-speed-a.txt")
        self.assertEqual((ROOT / "results/apple-line-alloc.txt").read_bytes(),
                         (ROOT / "results/line-alloc.txt").read_bytes())

    def test_line_allocation_workloads(self):
        layout = runpy.run_path(ROOT / "line-speed.py")
        rows = (ROOT / "results/line-alloc.txt").read_text().splitlines()
        expected = [(case, width) for case in layout["CASES"]
                    for width in (1024 if case in runner["CASES"] else 2048, 320)]
        self.assertEqual(len(rows), len(expected))
        for row, (case, width) in zip(rows, expected, strict=True):
            name, measured_width, calls, size = row.split()
            self.assertEqual((name, int(measured_width)), (case, width))
            self.assertGreater(int(calls), 0)
            self.assertGreaterEqual(int(size), int(calls))

    def check_reports(self, prefix, unit, lines, cases=runner["CASES"],
                      stages=("scroll", "repaint"), fixture="paint-work-a.txt"):
        # Match input and scene counts to the original Linux study before
        # deriving latency summaries for either platform.
        fixtures = (ROOT / "results" / fixture).read_text().splitlines()
        reference = [line for line in fixtures if line.startswith(("# equal", "# workload"))]
        for report in (f"{prefix}-a.txt", f"{prefix}-b.txt"):
            data = (ROOT / "results" / report).read_text().splitlines()
            self.assertEqual([s for s in data if s.startswith(("# equal", "# workload"))], reference)
            self.assertEqual(data[-1], "# complete")
            self.assertEqual(len(data), lines)
            for name in cases:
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
                for column, stage in enumerate(stages):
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
