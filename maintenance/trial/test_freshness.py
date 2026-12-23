"""Validate time evidence with existing signed DER and a simulated slow check."""
from contextlib import redirect_stdout
from io import StringIO
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

import issuers
from publishers import TARGETS, digest
from refresh import reason, refresh
from review import Policy
from state import DAY, Refused, Store

ISSUE = 1798761600
FIXTURES = Path(__file__).resolve().parents[2] / "tests/mac-crypto/fixtures"


class Freshness(unittest.TestCase):
    def test_expiry_during_final_verification_never_publishes(self):
        with tempfile.TemporaryDirectory() as temp, redirect_stdout(StringIO()):
            folder = Path(temp) / "private"
            pins = {k: digest(b"{}") for k in TARGETS if k not in ("rootca3", "e2m03")}
            elapsed = 0

            def verify(key, data, now):
                nonlocal elapsed
                elapsed += 1
                return dict(issued=ISSUE, expires=ISSUE + 4, number=7, sha256=digest(data))

            with patch("refresh.APPROVED", Policy(pins, ISSUE)), self.assertRaises(Refused):
                refresh(folder, lambda _: b"{}", verify, lambda: ISSUE + elapsed)
            with Store(folder) as store:
                self.assertEqual(store.snapshots, [])
                self.assertEqual(store.last, ISSUE)

    def setUp(self):
        if sys.platform == "linux":
            binary = "/usr/bin/openssl"
            version = subprocess.check_output([binary, "version"], env={"OPENSSL_CONF": "/dev/null"})
            self.assertTrue(version.startswith(b"OpenSSL 3."))
            tool = patch.object(issuers, "_TOOL", (binary, version))
            tool.start()
            self.addCleanup(tool.stop)
        checksums = (FIXTURES.parent / "SHA256SUMS").read_text().splitlines()
        self.pins = {Path(f).stem: (FIXTURES / Path(f).name, h) for h, f in
                     (row.split() for row in checksums)}
        self.pin = patch.object(issuers, "_PINS", {"e2m03": self.pins["issuer"]})
        self.pin.start()
        self.addCleanup(self.pin.stop)

    def observations(self, name, at, expected):
        path, pin = self.pins[name]
        raw = path.read_bytes()
        self.assertEqual(digest(raw), pin)
        with self.assertRaises(issuers.SignedRefusal) as failure:
            issuers.check_crl("e2m03", raw, at)
        self.assertEqual(failure.exception.category, expected)
        return failure.exception

    def test_clock_rollback_and_ct_expiry_during_final_sync(self):
        for final in (ISSUE - 1, ISSUE + 1):
            with tempfile.TemporaryDirectory() as temp, redirect_stdout(StringIO()):
                folder = Path(temp) / "local"
                pins = {k: digest(b"{}") for k in TARGETS if k not in ("rootca3", "e2m03")}
                clock = iter([ISSUE, ISSUE, ISSUE, ISSUE, final])

                def verify(key, data, now):
                    return dict(issued=now, expires=now + 60, number=1, sha256=digest(data))

                policy = Policy(pins, ISSUE - 7 * DAY)
                with patch("refresh.APPROVED", policy), self.assertRaises(Refused):
                    refresh(folder, lambda _: b"{}", verify, lambda: next(clock))
                with Store(folder) as state:
                    self.assertEqual(state.snapshots, [])
                    self.assertEqual(state.last, ISSUE)

    def test_wrong_issuer_or_bad_date_cannot_supply_a_time_receipt(self):
        report = b"issuer=CN=issuer\nlastUpdate=2027-01-01 00:00:00Z\nnextUpdate=2027-01-03 00:00:00Z\n"
        for data in (report.replace(b"CN=issuer", b"CN=other"), report + b"x",
                     report.replace(b"01-03", b"02-30"), report.replace(b"Z", b"+0100")):
            with self.assertRaises(ValueError) as error:
                issuers.checked_dates(data, "CN=issuer", 0, ISSUE)
            self.assertNotIsInstance(error.exception, issuers.SignedRefusal)

    def test_signed_age_and_expiry_are_distinguishable(self):
        self.assertEqual(self.observations("future", ISSUE, "future").issued, ISSUE + 1)
        self.assertEqual(self.observations("short", ISSUE + 60, "expired").expires, ISSUE + 60)
        age = self.observations("issuer-list", ISSUE + DAY, "age")
        self.assertEqual((age.issued, age.expires), (ISSUE, ISSUE + 2 * DAY))

    def test_unverified_data_never_gets_a_signed_time_receipt(self):
        with self.assertRaises(ValueError) as failure:
            issuers.check_crl("e2m03", self.pins["wrong-key"][0].read_bytes(), ISSUE)
        self.assertNotIsInstance(failure.exception, issuers.SignedRefusal)

    def test_scope_failure_retains_only_authenticated_dates(self):
        with patch.object(issuers, "_metadata", side_effect=ValueError("external text")):
            error = self.observations("issuer-list", ISSUE, "profile")
        self.assertEqual(error.issued, ISSUE)
        self.assertNotIn("external text", reason(error))
        self.assertIn("profile", reason(error))

    def test_date_parser_disagreement_prevents_admission(self):
        with patch.object(issuers, "_metadata", return_value={
                "issued": ISSUE + 1, "expires": ISSUE + 2 * DAY, "number": 2}):
            self.observations("issuer-list", ISSUE, "disagreement")
