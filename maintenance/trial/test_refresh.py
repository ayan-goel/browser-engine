from contextlib import redirect_stdout
from io import StringIO
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from publishers import batch, digest
from refresh import PublicText, describe, layout, reason, refresh
from state import DAY, Refused, Store
from synthetic import inputs, policy


class Refresh(unittest.TestCase):
    def test_only_fixed_errors_are_disclosed(self):
        message = "CRL outside freshness window"
        self.assertEqual(reason(ValueError(message)), message)
        self.assertEqual(reason(ValueError("document controlled text")), "ValueError")

    def test_notices_ignore_scripts_and_escape_control_characters(self):
        parser = PublicText()
        parser.feed("<script>license</script><a href='other'>Terms of use</a><p>copyright\x1b</p>")
        self.assertEqual(parser.parts, ["'Terms of use'", "'copyright\\x1b'"])

    def test_notices_in_plain_text_are_found_past_the_first_line(self):
        parser = PublicText()
        parser.feed("x" * 300 + "\n\nCopyright Example. All rights reserved.\n")
        self.assertEqual(parser.parts, ["'Copyright Example. All rights reserved.'"])

    def test_receipt_shows_the_schema_key_without_printing_its_value(self):
        with redirect_stdout(StringIO()) as output:
            describe("apple", b'{"$schema":"never-print","$other":{"inner":2},"logs":[{"version":"1"}]}')
        report = output.getvalue()
        self.assertIn("apple fields ['$schema', 'logs']", report)
        self.assertIn("apple layout ['$schema', 'logs', 'logs.version']", report)
        self.assertNotIn("never-print", report)
        self.assertNotIn("$other", report)

    def test_a_layout_shows_places_and_no_values(self):
        names, dates = layout({"version": "525", "operators": [{"name": "Secret", "logs": [
            {"state": {"usable": {"timestamp": "2026-01-02T03:04:05Z"}}, "x\x1b": 1}]}]})
        self.assertEqual(names, ["operators", "operators.logs", "operators.logs.state", "operators.logs.state.usable",
                                 "operators.logs.state.usable.timestamp", "operators.name", "version"])
        self.assertEqual(dates, ["9999-99-99T99:99:99Z"])

    def attempt(self, folder, clock, get=None):
        files = inputs()

        def verify(key, raw, now):
            return dict(issued=now, expires=now + 60, sha256=digest(raw), number=1)

        with patch("refresh.APPROVED", (policy(files),)), redirect_stdout(StringIO()):
            refresh(folder, "e2m04", get or files.__getitem__, verify, clock)

    def test_list_is_dated_before_its_request_and_survives_no_clock_step(self):
        with tempfile.TemporaryDirectory() as temp:
            now = 123 * DAY
            files = inputs()

            def slow(key):
                nonlocal now
                now += 5
                return files[key]

            self.attempt(Path(temp) / "a", lambda: now, slow)
            with Store(Path(temp) / "a") as store:
                # The two CRL requests take ten seconds before this one starts.
                item = store.snapshots[0]
                self.assertEqual((item["ct"]["fetched"], item["checked"]), (123 * DAY + 10, 123 * DAY + 25))
                self.assertEqual([item[k]["fetched"] for k in ("rootca3", "e2m04")], [123 * DAY, 123 * DAY + 5])

            # Step the clock forward for the list request, then back again.
            start = 200 * DAY
            clock = iter([start] * 5 + [start + 9] + [start] * 5)
            with self.assertRaisesRegex(Refused, "clock rollback"):
                self.attempt(Path(temp) / "b", lambda: next(clock))

    def test_an_unreviewed_fetch_is_discarded_after_one_request_each(self):
        with tempfile.TemporaryDirectory() as temp, redirect_stdout(StringIO()) as output:
            calls, files = [], inputs()

            def get(key):
                calls.append(key)
                return files[key]

            def verify(key, raw, now):
                return dict(issued=now, expires=now + 60, sha256=digest(raw), number=1)

            with self.assertRaisesRegex(Refused, "unreviewed publisher set"):
                refresh(Path(temp) / "a", "e2m04", get, verify, lambda: 123 * DAY)
            self.assertEqual(calls, list(batch("e2m04")))
            with Store(Path(temp) / "a") as store:
                self.assertEqual((store.last, store.snapshots), (123 * DAY, []))
                # The refused batch leaves two files, and nothing else, to read.
                for key in ("schema", "apple_policy"):
                    self.assertEqual(store.kept(key), files[key])
            self.assertEqual({p.name for p in (Path(temp) / "a").iterdir()}, {"record.json", "schema.json",
                                                                             "apple_policy.md"})
            # The receipt carries every value a reviewer has to copy.
            for text in (digest(files["apple"]), "version 525", "assetVersion 33", f"apple fetched at {123 * DAY}",
                         f"rootca3 fetched at {123 * DAY}", f"e2m04 fetched at {123 * DAY}"):
                self.assertIn(text, output.getvalue())

    def test_an_unapproved_issuer_is_refused_before_the_day_is_charged(self):
        with tempfile.TemporaryDirectory() as temp:
            for authority in ("e2m02", "rootca3", None):
                with self.assertRaisesRegex(Refused, "unapproved issuer"):
                    refresh(Path(temp) / "a", authority, self.fail, self.fail, self.fail)
            self.assertFalse((Path(temp) / "a").exists())

    def test_failed_attempt_charges_day_and_keeps_prior_snapshot(self):
        with tempfile.TemporaryDirectory() as temp, redirect_stdout(StringIO()):
            folder = Path(temp) / "owner"
            date = 123 * DAY
            calls = []
            files = inputs()

            def get(key):
                calls.append(key)
                if date > 123 * DAY and key == "rootca3":
                    raise Refused("publisher unavailable")
                return files[key]

            def verify(key, raw, now):
                return dict(issued=now, expires=now + 60, sha256=digest(raw), number=123)

            with patch("refresh.APPROVED", (policy(files),)):
                refresh(folder, "e2m04", get, verify, lambda: date)
                date += DAY
                with self.assertRaises(Refused):
                    refresh(folder, "e2m04", get, verify, lambda: date)
                with self.assertRaises(Refused):
                    refresh(folder, "e2m04", get, verify, lambda: date + 1)
            self.assertEqual(calls, list(batch("e2m04")) * 2)
            with Store(folder) as store:
                self.assertEqual(store.last, date)
                self.assertEqual(len(store.snapshots), 1)
                self.assertEqual(store.snapshots[0]["checked"], date - DAY)
