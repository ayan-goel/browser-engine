"""Control the comparison independently of network access or a Cargo cache."""
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from review import classify, pinned, wasmi_source
from sources import SourceError


class ReviewScope(unittest.TestCase):
    def test_paths_are_not_rename_or_similarity_matches(self):
        old = {"same": b"", "before": b"moved", "both": b"a\n"}
        new = {"same": b"", "after": b"moved", "both": b"a\r\n"}
        self.assertEqual(classify(old, new), {
            "after": "added", "before": "removed", "both": "changed", "same": "equal",
        })

    def test_includes_generators_and_inline_tests_but_not_external_suites(self):
        for name in ("src/lib.rs", "src/tests/mod.rs", "build.rs", "build/display/mod.rs"):
            self.assertTrue(wasmi_source(Path(name)), name)
        for name in ("Cargo.toml", "tests/src/main.rs", "build.rs.bak", "builder/op.rs"):
            self.assertFalse(wasmi_source(Path(name)), name)

    def test_pin_checked_before_parsing(self):
        with TemporaryDirectory() as temp:
            path = Path(temp) / "private"
            path.write_bytes(b"unexpected")
            with self.assertRaisesRegex(SourceError, "digest") as error:
                pinned(path, "0" * 64)
            self.assertNotIn(temp, str(error.exception))
