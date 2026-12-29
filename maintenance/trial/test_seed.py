"""The browser starts from saved issuer data independently of any page."""
from contextlib import redirect_stdout
from io import StringIO
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

from publishers import digest
from refresh import refresh
from seed import encode, installation
from state import DAY, Refused, Store
from synthetic import inputs, policy


class Seed(unittest.TestCase):
    def setUp(self):
        temp = TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.folder = Path(temp.name) / "data"
        self.files = {**inputs(), "rootca3": b"first", "e2m04": b"second"}
        self.review = (policy(self.files),)
        self.now = 100 * DAY
        out = StringIO()
        with patch("refresh.APPROVED", self.review), redirect_stdout(out):
            refresh(self.folder, "e2m04", self.files.__getitem__, self.verify, lambda: self.now)
        self.receipt = out.getvalue() + "Staged one verified offline snapshot\nexit 0\n"

    def verify(self, role, raw, now):
        return dict(issued=self.now, expires=self.now + DAY, number=384, sha256=digest(raw))

    def read(self, at=None):
        with Store(self.folder) as state:
            return encode(state, self.receipt, lambda: at or self.now, self.review, self.verify)

    def test_import_preserves_times_numbers_and_bytes_without_a_page(self):
        raw = self.read(self.now + 120)
        self.assertEqual(raw[:4], b"BET\x01")
        self.assertEqual(raw.count(self.now.to_bytes(8, "big")), 5)
        self.assertEqual(raw.count((384).to_bytes(20, "big")), 2)
        self.assertTrue(raw.endswith(b"second"))
        self.assertIn(self.files["apple"], raw)
        self.assertNotIn(b"fixture.test", raw)
        self.assertEqual(raw, self.read(self.now + DAY - 1))

    def test_no_stale_or_unconfirmed_bootstrap(self):
        for at in [self.now - 1, self.now + DAY]:
            with self.assertRaises(Refused):
                self.read(at)
        self.receipt = self.receipt.replace("exit 0", "exit 1")
        with self.assertRaises(Refused):
            self.read()

    def test_rebuild_keeps_exact_times_and_never_revives_expired_page_data(self):
        original = self.read()
        with Store(self.folder) as state:
            def late():
                return self.now + 10 * DAY

            rebuilt = installation(state, self.receipt, late, self.review, self.verify)
            self.assertEqual(original, rebuilt)
            with self.assertRaises(Refused):
                encode(state, self.receipt, late, self.review, self.verify)
            with self.assertRaises(Refused):
                installation(state, self.receipt, lambda: self.now - 1, self.review, self.verify)
            with self.assertRaises(Refused):
                installation(state, self.receipt + "exit 0\n", late, self.review, self.verify)
            state.snapshots[0]["rootca3"]["number"] += 1
            with self.assertRaises(Refused):
                installation(state, self.receipt, late, self.review, self.verify)

    def test_later_failed_refresh_cannot_fall_back(self):
        with Store(self.folder) as state:
            state.reserve(self.now + DAY)
            with self.assertRaises(Refused):
                installation(state, self.receipt, lambda: self.now + DAY, self.review, self.verify)
        with self.assertRaises(Refused):
            self.read(self.now + DAY)
