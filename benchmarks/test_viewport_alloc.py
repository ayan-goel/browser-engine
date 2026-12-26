"""Exercise allocation replay without running a benchmark."""
import unittest

from native import UNMARKED
from viewport_alloc import case_rows


class Replay(unittest.TestCase):
    def setUp(self):
        self.lines = [
            "# case=guide nodes=55 html=1040 assets=0 offset=11 "
            "derived_visits=53 wide_items=17 narrow_items=27",
            "guide,warm,1,2,2000000,5,100,3,700000",
            "guide,warm,2,9,3000000,9,999,9,800000",
            "guide,warm,3,8,3000000,8,999,8,800000",
        ]
        self.lines.extend(f"guide,sample,{n},1,1966080,4,80,1,614400" for n in range(1, 101))

    def test_first_and_steady_resize_keep_both_partitions(self):
        rows = case_rows(iter(self.lines), "guide")
        self.assertEqual(len(rows), 101)
        self.assertEqual(rows[0], (2, 2000000, 5, 100, 3, 700000, 8, 700100))
        self.assertEqual(set(rows[1:]), {(1, 1966080, 4, 80, 1, 614400, 5, 614480)})

    def test_reports_without_markers_keep_their_own_counts(self):
        self.lines[0] = self.lines[0].replace("=17 ", "=14 ").replace("=27", "=24").replace("=11 ", "=45 ")
        self.assertEqual(len(case_rows(iter(self.lines), "guide", UNMARKED)), 101)
        with self.assertRaises(ValueError):
            case_rows(iter(self.lines), "guide")

    def test_wrong_case_work_order_or_missing_frame_is_rejected(self):
        for n, before, after in [(0, "offset=11", "offset=257"), (0, "27", "28"), (1, "guide", "index"),
                                 (2, "warm", "sample"), (4, "sample,1", "sample,2"),
                                 (5, "614400", "614399"), (6, "1966080", "1966079"),
                                 (7, ",4,", ",0,"), (8, ",80,", ",,")]:
            with self.subTest(field=before):
                lines = self.lines.copy()
                lines[n] = lines[n].replace(before, after)
                with self.assertRaises(ValueError):
                    case_rows(iter(lines), "guide")
        with self.assertRaises(ValueError):
            case_rows(iter(self.lines[:-1]), "guide")


if __name__ == "__main__":
    unittest.main()
