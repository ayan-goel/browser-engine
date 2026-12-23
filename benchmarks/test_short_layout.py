"""Recalculate paired reports and check independent offline work counters."""
from pathlib import Path
import runpy
from struct import unpack_from
import unittest

import test_paint_work

ROOT = Path(__file__).parent
study = runpy.run_path(ROOT / "short-layout.py")


class ShortLayout(unittest.TestCase):
    def test_paired_reports(self):
        checks = test_paint_work.PaintRunner()
        for kind in ("layout", "replay"):
            cases = study["CASES"] if kind == "layout" else study["REPLAY"]
            checks.check_reports(f"short-{kind}", "KiB", 4 + 29 * len(cases), cases,
                                 ("wide", "narrow"), f"short-{kind}-a.txt")
        full, replay = [[line for line in self.rows(f"{mode}-a")
                         if line.startswith(("# equal", "# workload"))]
                        for mode in ("layout", "replay")]
        self.assertEqual(full[:len(replay)], replay)
        # Anchor each historical workload to its original independent counts.
        # Debug serialization can change with scene storage, so stream lengths
        # are compared only between the two new binaries.
        headers = {line for line in full if line.startswith("# workload")}
        old = (ROOT / "results/flow-cost-a.txt").read_text().splitlines()
        reference = {line for line in old if line.startswith("# workload")}
        reference.add("# workload short 8 201 0 1024 [1, 125, 4518] [3, 125, 1792]")
        self.assertEqual(headers, reference)

    def test_short_apple_replays(self):
        checks = test_paint_work.PaintRunner()
        for kind in ("layout", "replay"):
            cases = study["CASES"] if kind == "layout" else study["REPLAY"]
            for build in ("apple", "integrated"):
                checks.check_reports(f"short-{build}-{kind}", "bytes", 4 + 29 * len(cases),
                                     cases, ("wide", "narrow"), f"short-{kind}-a.txt")

    def rows(self, name):
        return (ROOT / "results" / f"short-{name}.txt").read_text().splitlines()

    def test_matching_allocations(self):
        expected = [(name, size) for name in study["CASES"]
                    for size in (study["wide"](name), 320)]
        for row, pair in zip(self.rows("alloc")[1:], expected, strict=True):
            case, width, calls, size, after, other = row.split()
            self.assertEqual((case, int(width)), pair)
            self.assertEqual((calls, size), (after, other))
            self.assertTrue(0 < int(calls) <= int(size))

    def test_guest_frames_and_budgets(self):
        expected = [(case, width) for case in study["GUEST"]
                    for width in (study["wide"](case), 320)]
        for row, pair in zip(self.rows("guest")[1:], expected, strict=True):
            case, width, size, f0, m0, f1, m1 = row.split()
            self.assertEqual((case, int(width)), pair)
            self.assertGreaterEqual(int(size), 46 + int(width) * 96 * 4)
            for fuel, memory in [(f0, m0), (f1, m1)]:
                self.assertTrue(0 < int(fuel) <= 500_000_000)
                self.assertTrue(0 < int(memory) <= 192 << 20)

    def test_color_packet_preserves_all_assets(self):
        raw = study["request"]("color", b"abc", 320)
        self.assertEqual(unpack_from("<I", raw, 28)[0], len(raw) - 32)
        cursor = 45 + 3
        for key in ("./color.css", "pattern.gif", "pattern.jpg", "pattern.png"):
            role, n, size = unpack_from("<BHI", raw, cursor)
            self.assertEqual(role, 1 if key.endswith("css") else 2)
            cursor += 7
            self.assertEqual(raw[cursor:cursor + n], key.encode())
            cursor += n
            self.assertEqual(raw[cursor:cursor + size],
                             (ROOT.parent / "tests/fixtures" / key).read_bytes())
            cursor += size
        self.assertEqual(cursor, len(raw))


if __name__ == "__main__":
    unittest.main()
