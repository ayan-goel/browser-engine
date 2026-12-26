"""Validate time evidence with existing signed DER and a simulated slow check."""
from base64 import b64encode
from contextlib import redirect_stdout
from io import StringIO
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

import issuers
from publishers import digest
from refresh import reason, refresh
from review import evaluate
from snapshots import restore
from state import DAY, Refused, Store
from synthetic import inputs, policy

ISSUE = 1798761600
FIXTURES = Path(__file__).resolve().parents[2] / "tests/mac-crypto/fixtures"


class Freshness(unittest.TestCase):
    def test_expiry_during_final_verification_never_publishes(self):
        with tempfile.TemporaryDirectory() as temp, redirect_stdout(StringIO()):
            folder = Path(temp) / "private"
            files = inputs()
            elapsed = 0

            def verify(key, data, now):
                nonlocal elapsed
                elapsed += 1
                return dict(issued=ISSUE, expires=ISSUE + 4, number=7, sha256=digest(data))

            reviews = (policy(files),)
            with patch("refresh.APPROVED", reviews), self.assertRaisesRegex(Refused, "CRL lifetime"):
                refresh(folder, "e2m04", files.__getitem__, verify, lambda: ISSUE + elapsed)
            self.assertEqual(elapsed, 4)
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
        self.pin = patch.object(issuers, "_PINS", {"e2m04": self.pins["issuer"]})
        self.pin.start()
        self.addCleanup(self.pin.stop)

    def test_restore_rechecks_both_synthetic_signatures_at_use(self):
        files = inputs()
        reviews = (policy(files),)
        for role, name in (("rootca3", "root-list"), ("e2m04", "issuer-list")):
            path, pin = self.pins[name]
            files[role] = path.read_bytes()
            self.assertEqual(digest(files[role]), pin)
        pins = {"rootca3": self.pins["root"], "e2m04": self.pins["issuer"]}
        with patch.object(issuers, "_PINS", pins):
            item = evaluate(files, dict(apple=ISSUE - 5, rootca3=ISSUE, e2m04=ISSUE), "e2m04", ISSUE, reviews, issuers.check_crl)
            verify = unittest.mock.Mock(wraps=issuers.check_crl)
            restored = restore([item], lambda: ISSUE + 1, reviews, verify)
            for role in pins:
                self.assertEqual(restored[role], files[role])
                verify.assert_any_call(role, files[role], ISSUE + 1)
            wrong, pin = self.pins["wrong-key"]
            self.assertEqual(digest(wrong.read_bytes()), pin)
            item["data"]["e2m04"] = b64encode(wrong.read_bytes()).decode()
            item["e2m04"]["sha256"] = pin
            with self.assertRaisesRegex(Refused, "CRL verification"):
                restore([item], lambda: ISSUE + 1, reviews, issuers.check_crl)

    def observations(self, name, at, expected):
        path, pin = self.pins[name]
        raw = path.read_bytes()
        self.assertEqual(digest(raw), pin)
        with self.assertRaises(issuers.SignedRefusal) as failure:
            issuers.check_crl("e2m04", raw, at)
        self.assertEqual(failure.exception.category, expected)
        return failure.exception

    def test_clock_rollback_or_a_late_final_check_never_publishes(self):
        for final in (ISSUE - 1, ISSUE + 7 * DAY):
            with tempfile.TemporaryDirectory() as temp, redirect_stdout(StringIO()):
                folder = Path(temp) / "local"
                files = inputs()
                # One reservation, five request starts, two issuer checks, one commit.
                clock = iter([ISSUE] * 9 + [final])

                def verify(key, data, now):
                    return dict(issued=now, expires=now + 60, number=1, sha256=digest(data))

                reviews = (policy(files),)
                error = "clock rollback" if final < ISSUE else "CT list check expired"
                with patch("refresh.APPROVED", reviews), self.assertRaisesRegex(Refused, error):
                    refresh(folder, "e2m04", files.__getitem__, verify, lambda: next(clock))
                self.assertIsNone(next(clock, None))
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

    def test_future_and_expired_lists_are_distinguishable(self):
        self.assertEqual(self.observations("future", ISSUE, "future").issued, ISSUE + 1)
        self.assertEqual(self.observations("short", ISSUE + 60, "expired").expires, ISSUE + 60)
        # A day after its issue a list still counts. It ends when it says so.
        path, _ = self.pins["issuer-list"]
        self.assertEqual(issuers.check_crl("e2m04", path.read_bytes(), ISSUE + 2 * DAY - 1)["issued"], ISSUE)
        late = self.observations("issuer-list", ISSUE + 2 * DAY, "expired")
        self.assertEqual((late.issued, late.expires), (ISSUE, ISSUE + 2 * DAY))

    def test_unverified_data_never_gets_a_signed_time_receipt(self):
        with self.assertRaises(ValueError) as failure:
            issuers.check_crl("e2m04", self.pins["wrong-key"][0].read_bytes(), ISSUE)
        self.assertNotIsInstance(failure.exception, issuers.SignedRefusal)

    def test_scope_failure_retains_only_authenticated_dates(self):
        with patch.object(issuers, "_metadata", side_effect=ValueError("external text")):
            error = self.observations("issuer-list", ISSUE,
                                      "profile {'X509v3 Authority Key Identifier': 1, 'X509v3 CRL Number': 1}")
        self.assertEqual(error.issued, ISSUE)
        self.assertNotIn("external text", reason(error))
        self.assertIn("X509v3 CRL Number", reason(error))

    def test_date_parser_disagreement_prevents_admission(self):
        with patch.object(issuers, "_metadata", return_value={
                "issued": ISSUE + 1, "expires": ISSUE + 2 * DAY, "number": 2}):
            self.observations("issuer-list", ISSUE, "disagreement")
