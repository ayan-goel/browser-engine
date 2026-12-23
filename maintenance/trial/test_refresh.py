from contextlib import redirect_stdout
from io import StringIO
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from publishers import TARGETS, digest
from refresh import PublicText, reason, refresh
from state import DAY, Refused, Store
from synthetic import policy


class Refresh(unittest.TestCase):
    def test_only_fixed_errors_are_disclosed(self):
        message = "CRL outside freshness window"
        self.assertEqual(reason(ValueError(message)), message)
        self.assertEqual(reason(ValueError("document controlled text")), "ValueError")

    def test_notices_ignore_scripts_and_escape_control_characters(self):
        parser = PublicText()
        parser.feed("<script>license</script><a href='other'>Terms of use</a><p>copyright\x1b</p>")
        self.assertEqual(parser.parts, ["'Terms of use'", "'copyright\\x1b'"])

    def test_failed_attempt_charges_day_and_keeps_prior_snapshot(self):
        with tempfile.TemporaryDirectory() as temp, redirect_stdout(StringIO()):
            folder = Path(temp) / "owner"
            date = 123 * DAY
            calls = []

            def get(key):
                calls.append(key)
                if date > 123 * DAY and key == "rootca3":
                    raise Refused("publisher unavailable")
                return b"{}"

            def verify(key, raw, now):
                return dict(issued=now, expires=now + 60, sha256=digest(raw), number=123)

            files = dict.fromkeys(TARGETS, b"{}")
            with patch("refresh.APPROVED", (policy(files, date, date),)):
                refresh(folder, get, verify, lambda: date)
                date += DAY
                with self.assertRaises(Refused):
                    refresh(folder, get, verify, lambda: date)
                with self.assertRaises(Refused):
                    refresh(folder, get, verify, lambda: date + 1)
            self.assertEqual(calls, list(TARGETS) * 2)
            with Store(folder) as store:
                self.assertEqual(store.last, date)
                self.assertEqual(len(store.snapshots), 1)
                self.assertEqual(store.snapshots[0]["checked"], date - DAY)
