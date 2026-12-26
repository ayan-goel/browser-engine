"""Check the version rules and refusals on invented advisories."""
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
import unittest

sys.path.insert(0, str(Path(__file__).parent))
from advisories import advisory, compare, version, within

LOCK = '''[[package]]
name = "own"
version = "0.1.0"

[[package]]
name = "engine-sys"
version = "0.14.0"
source = "registry+https://example.test"
'''


def note(ranges, extra=""):
    return f'```toml\n[advisory]\nid = "RUSTSEC-2026-0001"\npackage = "engine-sys"\n{extra}\n' \
           f"[versions]\n{ranges}\n```\n# Title\n"


class Advisories(unittest.TestCase):
    def test_ranges(self):
        for found, requirement, expected in [
            ("0.15.0", ">=0.15.0", True), ("0.14.9", ">=0.15.0", False), ("1.2.3", "^1.2", True),
            ("2.0.0", "^1.2", False), ("0.3.9", "^0.3.4", True), ("0.4.0", "^0.3.4", False),
            ("0.0.4", "^0.0.3", False), ("1.2.9", "~1.2.3", True), ("1.3.0", "~1.2.3", False),
            ("1.5.0", ">=1.4, <1.6", True), ("1.6.0", ">=1.4, <1.6", False), ("1.0.0-rc.1", ">=1.0.0", False),
            ("1.0.0", "=1.0.0", True), ("1.0.0+build", "<=1.0.0", True), ("1.0.0", "newest", False),
        ]:
            with self.subTest(found=found, requirement=requirement):
                self.assertEqual(within(version(found), requirement), expected)

    def test_only_a_safe_range_clears_a_locked_package(self):
        for ranges, extra, affected, passed in [
            ('patched = [">= 0.15.0"]', "", 1, 0), ('patched = [">= 0.14.0"]', "", 0, 1),
            ('patched = []\nunaffected = ["< 0.15"]', "", 0, 1), ("patched = []", "", 1, 0),
            ('patched = ["unreadable"]', "", 1, 0), ("patched = []", 'withdrawn = "2026-12-01"', 0, 0),
        ]:
            with self.subTest(ranges=ranges, extra=extra), TemporaryDirectory() as folder:
                place = Path(folder) / "crates/engine-sys"
                place.mkdir(parents=True)
                (place / "RUSTSEC-2026-0001.md").write_text(note(ranges, extra))
                count, bad, good = compare(LOCK, Path(folder))
                self.assertEqual((count, len(bad), len(good)), (1, affected, passed))

    def test_a_note_without_its_header_is_an_error(self):
        with self.assertRaises(ValueError):
            advisory("# Title only")


if __name__ == "__main__":
    unittest.main()
