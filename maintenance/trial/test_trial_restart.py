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

from publishers import TARGETS, digest
from refresh import refresh
from snapshots import restore
from state import DAY, RECORD, Refused, Store
from synthetic import policy


NOW = 100 * DAY
FILES = dict.fromkeys(TARGETS, b"{}")
FIRST = policy(FILES, NOW - 7 * DAY, NOW - 6 * DAY)
NEXT = {**FILES, "apple": b'{"second":true}'}
SECOND = policy(NEXT, NOW, NOW + DAY, b"next statement")


def verify(role, data, now):
    if data != FILES[role]:
        raise ValueError("wrong issuer bytes")
    issued = now - now % DAY
    return dict(issued=issued, expires=issued + DAY, number=issued, sha256=digest(data))


class Restart(unittest.TestCase):
    def setUp(self):
        work = TemporaryDirectory()
        self.addCleanup(work.cleanup)
        self.folder = Path(work.name) / "private"
        self.trial(FILES, (FIRST,), NOW)

    def trial(self, files, reviews, at, end=None):
        # The fifth sample follows the candidate write and sync.
        clock = iter([at] * 4 + [at if end is None else end])
        with patch("refresh.APPROVED", reviews), redirect_stdout(StringIO()):
            refresh(self.folder, files.__getitem__, verify, lambda: next(clock))

    def read(self):
        with Store(self.folder) as state:
            return state.snapshots

    def test_expired_prior_still_orders_revisions_but_cannot_authorize_use(self):
        reviews = (SECOND, FIRST)
        with self.assertRaises(Refused):
            restore(self.read(), lambda: NOW, reviews, verify)
        self.trial(NEXT, reviews, NOW + DAY)
        saved = self.read()
        self.assertEqual(len(saved), 2)
        self.assertEqual(restore(saved, lambda: NOW + DAY + 1, reviews, verify)["apple"], NEXT["apple"])
        for bad in (None, (SECOND,), (SECOND, replace(FIRST, source=b"changed")), (SECOND, FIRST, FIRST)):
            with self.assertRaises(Refused):
                restore(saved, lambda: NOW + DAY, bad, verify)
        for changed in (saved[::-1], [saved[1]], [], saved + [saved[1]]):
            with self.assertRaises(Refused):
                restore(changed, lambda: NOW + DAY, reviews, verify)

    def test_replay_of_a_still_fresh_list_fails_across_restart(self):
        self.trial(NEXT, (SECOND, FIRST), NOW + DAY)
        third = {**FILES, "apple": b'{"third":true}'}
        later = policy(third, NOW + DAY + 1, NOW + 2 * DAY, b"third statement")
        self.trial(third, (later, SECOND, FIRST), NOW + 2 * DAY)
        before = self.read()
        with self.assertRaisesRegex(Refused, "CT rollback"):
            self.trial(NEXT, (SECOND, later), NOW + 3 * DAY)
        self.assertEqual(self.read(), before)

    def test_conflicting_review_or_corrupt_prior_stops_before_reservation(self):
        self.trial(NEXT, (SECOND, FIRST), NOW + DAY)
        record = self.folder / RECORD
        original = json.loads(record.read_bytes())
        for key in ("checked", "claim", "pins", "data", "rootca3", "e2m03"):
            damaged = deepcopy(original)
            del damaged["snapshots"][1][key]
            record.write_text(json.dumps(damaged))
            before = record.read_bytes()
            with self.subTest(key=key), self.assertRaises(Refused):
                self.trial({}, (SECOND, FIRST), NOW + 2 * DAY)
            self.assertEqual(record.read_bytes(), before)
        record.write_text(json.dumps(original))
        for reviews in (None, (SECOND,), (SECOND, FIRST, replace(FIRST, apple_reuse="different"))):
            with self.assertRaises(Refused):
                self.trial({}, reviews, NOW + 2 * DAY)
        self.assertEqual(json.loads(record.read_bytes()), original)

    def test_local_digest_rewrite_cannot_replace_either_list_or_issuer(self):
        self.trial(NEXT, (SECOND, FIRST), NOW + DAY)
        for index in (0, 1):
            for key in ("apple", "rootca3", "e2m03"):
                saved = self.read()
                item = saved[index]
                item["data"][key] = b64encode(b"changed").decode()
                if key == "apple":
                    item["pins"][key] = item["claim"]["list_sha256"] = digest(b"changed")
                else:
                    item[key]["sha256"] = digest(b"changed")
                with self.subTest(index=index, key=key), self.assertRaises(Refused):
                    restore(saved, lambda: NOW + DAY, (SECOND, FIRST), verify)

    def test_no_inferred_bound_or_unverified_local_metadata(self):
        for key, value in (("source_sha256", digest(b"other")), ("earliest", NOW - 7 * DAY + 1),
                           ("latest", NOW), ("earliest", None)):
            saved = self.read()
            saved[0]["claim"][key] = value
            with self.assertRaises(Refused):
                restore(saved, lambda: NOW, (FIRST,), verify)
        for key in ("number", "issued", "expires"):
            for transform in (float, lambda n: n + 1):
                saved = self.read()
                saved[0]["e2m03"][key] = transform(saved[0]["e2m03"][key])
                with self.assertRaises(Refused):
                    restore(saved, lambda: NOW, (FIRST,), verify)
        saved = self.read()
        del saved[0]["claim"]
        saved[0]["published"] = NOW
        with self.assertRaises(Refused):
            restore(saved, lambda: NOW, (FIRST,), verify)

    def test_touching_interval_fails_across_restart(self):
        touching = policy(NEXT, FIRST.claim.latest, NOW, b"second")
        before = self.read()
        with self.assertRaisesRegex(Refused, "CT rollback"):
            self.trial(NEXT, (touching, FIRST), NOW + DAY)
        self.assertEqual(self.read(), before)

    def test_earliest_expires_at_sync_and_preserves_existing_pair(self):
        self.trial(NEXT, (SECOND, FIRST), NOW + DAY)
        before = self.read()
        boundary = NOW + 7 * DAY
        with self.assertRaisesRegex(Refused, "CT publication age"):
            self.trial(NEXT, (SECOND, FIRST), boundary, boundary + 1)
        with Store(self.folder) as state:
            self.assertEqual(state.last, boundary)
            self.assertEqual(state.snapshots, before)
