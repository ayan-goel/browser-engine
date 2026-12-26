"""Exercise the report checker without requiring either benchmark host."""
from pathlib import Path
import unittest

from native import EARLIER, FACTOR, SEPARATE, UNMARKED, WORK, baseline, check_report, current, scroll_offset

ROOT = Path(__file__).parent
RAW = (ROOT / "results/linux-6c96917-a.txt").read_text()
REVISION = RAW.split()[1].split("=")[1]


class Baseline(unittest.TestCase):
    def test_reference(self):
        cases = check_report(RAW, REVISION)
        self.assertEqual(len(cases), 6)
        self.assertEqual(cases["index"], (6650174, 1083288, 522326, 7756 * 1024))

    def test_one_report_cannot_mix_baselines(self):
        # Moving only one page to the current counts must fail both ways.
        for page, old, new in (("guide", 57, 55), ("index", 110, 108)):
            head = f"# case={page} "
            mixed = "\n".join(line.replace(f"nodes={old} ", f"nodes={new} ") if line.startswith(head)
                              else line for line in RAW.splitlines())
            self.assertNotEqual(mixed, RAW.rstrip("\n"))
            with self.assertRaises(ValueError):
                check_report(mixed, REVISION)
        with self.assertRaises(ValueError):
            current(RAW)

    def test_each_whole_baseline_is_recognized(self):
        for work in (WORK, FACTOR, SEPARATE, UNMARKED, EARLIER):
            _, _, nodes, _, items, *_ = work["index"]
            height = work["guide"][5]
            for label, place in (("items", f"height={height}"),
                                 ("wide_items", f"offset={scroll_offset(height)}")):
                report = f"# case=index nodes={nodes} \n# {label}={items} \n# case=guide {place} \n"
                self.assertIs(baseline(report), work)
        # Any other mix falls back to the current counts, which refuse it.
        mixed = "# case=index nodes=108 \n# items=34 \n# case=guide offset=29 \n"
        self.assertIs(baseline(mixed), WORK)

    def test_darwin_units(self):
        converted = RAW.replace("# os=Linux ", "# os=Darwin ").replace("peak_rss_kib", "peak_rss_bytes")
        self.assertEqual(check_report(converted, REVISION)["index"][3], 7756)
        with self.assertRaises(ValueError):
            check_report(RAW.replace("# os=Linux ", "# os=Darwin "), REVISION)

    def test_corrupt(self):
        for old, new in [
            ("tree=clean", "tree=dirty"), ("6c96917", "7c96917"),
            ("nodes=1000 ", "nodes=2000 "), ("index,warmup,2", "index,sample,2"),
            ("index,sample,2", "index,sample,1"), ("6507657", "6507658"),
            ("html,20", "html,19"), ("43787.5", "43787"), ("3213.5", "3213"),
            ("index,css", "index,html"), ("peak_rss_kib=7756", "peak_rss_kib=0"),
            ("# complete", ""), ("# complete", "# complete\nother"),
        ]:
            with self.subTest(field=old):
                self.assertIn(old, RAW)
                with self.assertRaises(ValueError):
                    check_report(RAW.replace(old, new, 1), REVISION)


if __name__ == "__main__":
    unittest.main()
