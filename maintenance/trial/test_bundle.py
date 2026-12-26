"""The step from a staged set to the compiled constant, on synthetic bytes."""
from contextlib import redirect_stdout
from io import StringIO
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

from bundle import prepare, render, split
from publishers import digest
from refresh import refresh
from schema import prose, text
from state import DAY, Refused, Store
from synthetic import inputs, policy

NOW = 100 * DAY
PAGE = "https://page.fixture.test/"
FILES = {**inputs(), "rootca3": b"root list", "e2m04": b"leaf list"}


def verify(role, raw, now):
    return dict(issued=NOW, expires=NOW + DAY, number=300, sha256=digest(raw))


class Bundle(unittest.TestCase):
    def setUp(self):
        work = TemporaryDirectory()
        self.addCleanup(work.cleanup)
        self.root = Path(work.name)
        self.review = (policy(FILES),)
        output = StringIO()
        with patch("refresh.APPROVED", self.review), redirect_stdout(output):
            refresh(self.root / "record", "e2m04", FILES.__getitem__, verify, lambda: NOW)
        self.receipt = output.getvalue() + "Staged one verified offline snapshot\nexit 0\n"

    def prepare(self, page=PAGE, receipt=None, at=NOW + 60, policies=None, crl=verify):
        with Store(self.root / "record") as state:
            return prepare(state, page, receipt or self.receipt, self.root / "bundle", lambda: at,
                           policies or self.review, crl)

    def test_constant_names_one_page_and_holds_no_publisher_bytes(self):
        made = self.prepare()
        for expected in ('host: "page.fixture.test"', 'path: "/"', f"fetched: {NOW}", "version: 525",
                         "asset_version: 33", "0x01, 0x2c,", 'TRIAL_EVIDENCE_DIR"), "/apple.json"'):
            self.assertIn(expected, made)
        self.assertNotIn("root list", made)
        folder = self.root / "bundle"
        self.assertEqual(folder.stat().st_mode & 0o777, 0o700)
        self.assertEqual({p.name: p.read_bytes() for p in folder.iterdir()},
                         {"apple.json": FILES["apple"], "rootca3.crl": b"root list", "e2m04.crl": b"leaf list"})
        self.assertTrue(all(p.stat().st_mode & 0o777 == 0o600 for p in folder.iterdir()))
        # A second bundle never replaces the first one silently.
        with self.assertRaises(FileExistsError):
            self.prepare()

    def test_floors_come_from_the_earlier_set(self):
        with Store(self.root / "record") as state:
            now = state.snapshots[0]
        older = {**now, "ct": {**now["ct"], "version": 520}, "rootca3": {**now["rootca3"], "number": 7}}
        made = render(PAGE, [now, older])
        self.assertIn("version: 520", made)
        self.assertIn("0x00, 0x07,", made)
        # An earlier set from a sister issuer holds no number for this one.
        sister = {("e2m01" if key == "e2m04" else key): value for key, value in older.items()}
        self.assertEqual(render(PAGE, [now, {**sister, "authority": "e2m01"}]), made)

    def test_every_doubt_leaves_no_folder(self):
        def other(role, raw, now):
            raise ValueError("unsigned")

        # The receipt's own digest, time and ending must each be there once.
        lines = self.receipt.splitlines(keepends=True)
        cut = ["".join(line for line in lines if not line.startswith(start))
               for start in ("apple ", "rootca3 ", "e2m04 ", "Staged", "exit")]
        cases = [dict(receipt=text) for text in [*cut, self.receipt + "exit 0\n"]]
        cases += [dict(at=NOW + DAY), dict(at=NOW - 1), dict(policies=((),)), dict(crl=other),
                  dict(page="https://page.fixture.test/?a")]
        for case in cases:
            with self.subTest(case=list(case)), self.assertRaises((Refused, ValueError)):
                self.prepare(**case)
            self.assertFalse(os.path.lexists(self.root / "bundle"))

    def test_a_page_has_one_spelling(self):
        self.assertEqual(split("https://a.test/b/c.html"), ("a.test", "/b/c.html"))
        for page in ("", "https://a.test", "http://a.test/", "https://A.test/", "https://a.test/?q",
                     "https://a.test/#f", "https://a.test:443/", "https://u@a.test/", "https://127.0.0.1/",
                     "https://localhost/", "https://a.test/../b", "https://a.test/\n", 'https://a.test/"'):
            with self.subTest(page=page), self.assertRaises(Refused):
                split(page)

    def test_both_commands_start_in_an_isolated_interpreter(self):
        folder = Path(__file__).resolve().parent
        for name, words in (("schema.py", ["unknown"]), ("bundle.py", [])):
            run = subprocess.run([sys.executable, "-IB", str(folder / name), *words], capture_output=True, text=True)
            self.assertEqual((run.returncode, run.stderr[:8]), (1, "Expected"), run.stderr)

    def test_kept_files_are_escaped_for_the_terminal(self):
        self.assertEqual(prose("# A\n\x1b[2J\r é\u202e".encode()), "# A\n\\x1b[2J\\r \\xe9\\u202e")
        self.assertNotIn("\x1b", text(b'{"title": "\\u001b[2J"}'))
        with self.assertRaises(Refused):
            text(b'{"a": 1, "a": 2}')


if __name__ == "__main__":
    unittest.main()
