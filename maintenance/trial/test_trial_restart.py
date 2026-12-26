"""Model a new process by reopening a private record between synthetic trials."""
from base64 import b64encode
from contextlib import redirect_stdout
from copy import deepcopy
from dataclasses import replace
from io import StringIO
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

from publishers import digest
from refresh import refresh
from review import compare
from snapshots import restore
from state import DAY, RECORD, Refused, Store
from synthetic import ct_list, inputs, policy

NOW = 100 * DAY
FILES, NEXT = inputs(), inputs(526, 34)
FIRST, SECOND = policy(FILES), policy(NEXT)
BOTH = (SECOND, FIRST)


def verify(role, data, now):
    if data != FILES["rootca3"]:
        raise ValueError("wrong issuer bytes")
    issued = now - now % DAY
    return dict(issued=issued, expires=issued + DAY, number=issued, sha256=digest(data))


class Restart(unittest.TestCase):
    def setUp(self):
        work = TemporaryDirectory()
        self.addCleanup(work.cleanup)
        self.folder = Path(work.name) / "private"
        self.trial(FILES, (FIRST,), NOW)

    def trial(self, files, reviews, at, authority="e2m04"):
        with patch("refresh.APPROVED", reviews), redirect_stdout(StringIO()):
            refresh(self.folder, authority, files.__getitem__, verify, lambda: at)

    def read(self):
        with Store(self.folder) as state:
            return state.snapshots

    def test_a_later_check_of_the_same_list_renews_its_time(self):
        # Past day seven the first check is spent, but a new one still counts.
        self.trial(FILES, (FIRST,), NOW + 8 * DAY)
        self.assertEqual([item["ct"]["fetched"] for item in self.read()], [NOW + 8 * DAY, NOW])
        self.assertEqual(restore(self.read(), lambda: NOW + 8 * DAY, (FIRST,), verify)["apple"],
                         FILES["apple"])

    def test_expired_set_still_vetoes_an_older_list(self):
        self.trial(NEXT, BOTH, NOW + DAY)
        before = self.read()
        later = NOW + 30 * DAY
        with self.assertRaisesRegex(Refused, "CT list check expired"):
            restore(before, lambda: later, BOTH, verify)
        with self.assertRaisesRegex(Refused, "CT rollback"):
            self.trial(FILES, (FIRST, SECOND), later)
        with Store(self.folder) as state:
            self.assertEqual((state.last, state.snapshots), (later, before))

    def test_same_version_with_other_bytes_is_refused_across_restart(self):
        self.trial(NEXT, BOTH, NOW + DAY)
        before = self.read()
        changed = inputs(526, 34, operators=[1])
        # The history needs the held review, so a second one for the same
        # version is ambiguous. Without it the held set is unreviewed.
        for reviews in ((policy(changed), SECOND, FIRST), (policy(changed), FIRST)):
            with self.assertRaises(Refused):
                self.trial(changed, reviews, NOW + 2 * DAY)
        self.assertEqual(self.read(), before)

    def test_policy_change_with_the_same_list_needs_its_own_review(self):
        moved = {**FILES, "apple_policy": b"new policy text"}
        with self.assertRaises(Refused):
            self.trial(moved, (FIRST,), NOW + DAY)
        self.trial(moved, (policy(moved), FIRST), NOW + 2 * DAY)
        self.assertEqual(len(self.read()), 2)

    def test_a_renewal_under_a_sister_issuer_keeps_the_root_and_list_history(self):
        sister = {"e2m01" if key == "e2m04" else key: raw for key, raw in FILES.items()}
        self.trial(sister, (FIRST,), NOW + DAY, "e2m01")
        saved = self.read()
        self.assertEqual([item["authority"] for item in saved], ["e2m01", "e2m04"])
        self.assertEqual(set(restore(saved, lambda: NOW + DAY, (FIRST,), verify)),
                         {"apple", "rootca3", "e2m01"})
        for change in ({"authority": "e2m04"}, {"authority": "e2m02"}, {"authority": None}):
            bad = [{**saved[0], **change}, saved[1]]
            with self.subTest(change=change), self.assertRaises(Refused):
                restore(bad, lambda: NOW + DAY, (FIRST,), verify)
        # The root's list still may not go back when the authority changes.
        older = deepcopy(saved)
        older[1]["rootca3"]["number"] += 2 * DAY
        with self.assertRaisesRegex(Refused, "CRL rollback"):
            compare(older[1], older[0])

    def test_missing_reviews_and_reordered_history_are_refused(self):
        self.trial(NEXT, BOTH, NOW + DAY)
        saved = self.read()
        self.assertEqual(restore(saved, lambda: NOW + DAY + 1, BOTH, verify)["apple"], NEXT["apple"])
        for bad in (None, (SECOND,), (FIRST, SECOND), (SECOND, FIRST, FIRST)):
            with self.assertRaises(Refused):
                restore(saved, lambda: NOW + DAY, bad, verify)
        for changed in (saved[::-1], [saved[1]], [], saved + [saved[1]]):
            with self.assertRaises(Refused):
                restore(changed, lambda: NOW + DAY, BOTH, verify)

    def test_corrupt_prior_or_review_stops_before_reservation(self):
        self.trial(NEXT, BOTH, NOW + DAY)
        record = self.folder / RECORD
        original = json.loads(record.read_bytes())
        for key in ("checked", "ct", "pins", "data", "rootca3", "e2m04"):
            damaged = deepcopy(original)
            del damaged["snapshots"][1][key]
            record.write_text(json.dumps(damaged))
            before = record.read_bytes()
            with self.subTest(key=key), self.assertRaises(Refused):
                self.trial({}, BOTH, NOW + 2 * DAY)
            self.assertEqual(record.read_bytes(), before)
        record.write_text(json.dumps(original))
        for reviews in (None, (SECOND,), (SECOND, FIRST, replace(FIRST, apple_reuse="different"))):
            with self.assertRaises(Refused):
                self.trial({}, reviews, NOW + 2 * DAY)
        self.assertEqual(json.loads(record.read_bytes()), original)

    def test_rewritten_digests_cannot_replace_a_list_or_crl(self):
        self.trial(NEXT, BOTH, NOW + DAY)
        for index in (0, 1):
            for key, raw in (("apple", ct_list(900, 90)), ("rootca3", b"changed"), ("e2m04", b"changed")):
                saved = self.read()
                item = saved[index]
                item["data"][key] = b64encode(raw).decode()
                if key == "apple":
                    item["pins"][key] = item["ct"]["sha256"] = digest(raw)
                    item["ct"].update(version=900, asset_version=90)
                else:
                    item[key]["sha256"] = digest(raw)
                with self.subTest(index=index, key=key), self.assertRaises(Refused):
                    restore(saved, lambda: NOW + DAY, BOTH, verify)

    def test_rewritten_issuer_metadata_is_refused(self):
        for key in ("number", "issued", "expires"):
            for transform in (float, lambda n: n + 1):
                saved = self.read()
                saved[0]["e2m04"][key] = transform(saved[0]["e2m04"][key])
                with self.assertRaises(Refused):
                    restore(saved, lambda: NOW, (FIRST,), verify)
