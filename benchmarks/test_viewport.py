"""Keep warm-ups, ordering and tail estimation independent of a benchmark host."""
import unittest

from viewport import case_rows, statistics


class Viewport(unittest.TestCase):
    def test_nearest_rank(self):
        self.assertEqual(statistics(list(range(100, 0, -1))), (50.5, 25, 95))
        with self.assertRaises(ValueError):
            statistics(range(99))

    def test_replay(self):
        lines = ["# case=1000 nodes=1000 html=6039 assets=0 offset=257 "
                 "derived_visits=998 wide_items=994 narrow_items=994"]
        lines.extend(f"1000,warm,{i},999,999,999,1998" for i in range(1, 4))
        lines.extend(f"1000,sample,{i},{i},3,7,10" for i in range(1, 101))
        lines.append("# case=1000 peak_rss_kib=42 user_s=0.02 system_s=0.01")
        columns, memory = case_rows(iter(lines), "1000")
        self.assertEqual(memory, 42)
        darwin = lines[:-1] + [lines[-1].replace("kib=42", "bytes=43008")]
        self.assertEqual(case_rows(iter(darwin), "1000", "bytes"), (columns, memory))
        with self.assertRaises(ValueError):
            case_rows(iter(darwin), "1000")
        self.assertEqual(columns[0], (50.5, 25, 95))
        self.assertEqual(columns[-1], (10, 0, 10))
        for index, old, new in [(0, "257", "240"), (0, "998", "999"), (1, "warm", "sample"),
                                (5, "sample,2", "sample,1"), (7, ",10", ",11"),
                                (9, ",3,", ",0,"), (-1, "42", "0")]:
            with self.subTest(field=old):
                changed = lines.copy()
                self.assertIn(old, changed[index])
                changed[index] = changed[index].replace(old, new)
                with self.assertRaises(ValueError):
                    case_rows(iter(changed), "1000")
        with self.assertRaises(ValueError):
            case_rows(iter(lines[:-1]), "1000")


if __name__ == "__main__":
    unittest.main()
