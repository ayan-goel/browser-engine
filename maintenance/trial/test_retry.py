"""One charged M01 retry, with synthetic inputs and no network."""
import contextlib
import hashlib
import io
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

import scope
from refresh import refresh
from state import Store, Refused, DAY


ATTEMPT = 1798430658


def leaf(point=scope.LEAF_POINT, basic=b"\x30\x00"):
    # Tiny structural fixture only. The actual preflight requires the
    # reviewed digest and independently verifies the TLS chain and name.
    def extension(oid, value):
        return scope.short(48, scope.short(6, oid) + scope.short(4, value))

    fields = extension(scope.POINTS, point) + extension(scope.BASIC, basic)
    tbs = b"\xa0\x03\x02\x01\x02\x02\x01\x01" + b"\x30\x00" * 5
    tbs += scope.short(0xa3, scope.short(48, fields))
    return scope.short(48, scope.short(48, tbs) + b"\x30\x00\x03\x01\x00")


class Retry(unittest.TestCase):
    def setUp(self):
        work = TemporaryDirectory()
        self.addCleanup(work.cleanup)
        self.folder = Path(work.name) / "record"
        with Store(self.folder) as store:
            store.reserve(ATTEMPT)

    def test_leaf_requires_exact_reviewed_bytes_and_scoped_direct_name(self):
        good = leaf()
        with patch.object(scope, "LEAF", hashlib.sha256(good).hexdigest()):
            scope.check_leaf(good)
            for changed in [good[:-1], good + b"x", b"", leaf(point=b"")]:
                with self.assertRaises(ValueError):
                    scope.check_leaf(changed)
        for data in [leaf(point=scope.LEAF_POINT.replace(b"http:", b"HTTP:")),
                     leaf(point=scope.DIRECT), leaf(point=b"\x30\x00"),
                     leaf(basic=b"\x30\x03\x01\x01\xff")]:
            with patch.object(scope, "LEAF", hashlib.sha256(data).hexdigest()), self.assertRaises(ValueError):
                scope.check_leaf(data)

    def test_waiver_is_bound_to_one_failed_attempt_and_expires(self):
        for at in [ATTEMPT - 1, ATTEMPT, ATTEMPT + DAY, True]:
            with Store(self.folder) as store, self.assertRaises(Refused):
                store.reserve_m01_retry(at)
        with Store(self.folder) as store:
            with self.assertRaises(Refused):
                store.reserve(ATTEMPT + 1)
            store.reserve_m01_retry(ATTEMPT + 1)
            with self.assertRaises(Refused):
                store.reserve_m01_retry(ATTEMPT + 2)
        with Store(self.folder) as store:
            self.assertEqual(store.last, ATTEMPT + 1)
            with self.assertRaises(Refused):
                store.reserve_m01_retry(ATTEMPT + 2)
            with self.assertRaises(Refused):
                store.reserve(ATTEMPT + DAY)
            store.reserve(ATTEMPT + DAY + 1)

    def test_no_waiver_for_missing_state_or_saved_snapshot(self):
        with Store(self.folder.parent / "new") as store, self.assertRaises(Refused):
            store.reserve_m01_retry(ATTEMPT + 1)
        with Store(self.folder) as store, self.assertRaises(Refused):
            store.snapshots = [{}]
            store.reserve_m01_retry(ATTEMPT + 1)

    def test_mismatch_before_reservation_and_failed_fetch_charged(self):
        for role in ("e2m01", "e2m03", "e2m04"):
            with self.assertRaises(ValueError):
                refresh(self.folder, role, self.fail, self.fail, lambda: ATTEMPT + 1, retry_leaf=b"bad")
        now = ATTEMPT + 90
        with Store(self.folder) as store:
            self.assertEqual(store.last, ATTEMPT)
        with patch.object(scope, "LEAF", hashlib.sha256(leaf()).hexdigest()), contextlib.redirect_stdout(io.StringIO()):
            with self.assertRaises(Refused):
                refresh(self.folder, "e2m04", self.fail, self.fail, lambda: now, retry_leaf=leaf())

            def stopped(key):
                self.assertEqual(key, "rootca3")
                raise InterruptedErrorForTest

            with self.assertRaises(InterruptedErrorForTest):
                refresh(self.folder, "e2m01", stopped, self.fail, lambda: now, retry_leaf=leaf())
            with self.assertRaises(Refused):
                refresh(self.folder, "e2m01", self.fail, self.fail, lambda: now + 1, retry_leaf=leaf())
        with Store(self.folder) as store:
            self.assertEqual((store.last, store.snapshots), (now, []))


    def test_scoped_list_needs_preflight_and_one_success_cannot_be_replayed(self):
        import synthetic
        from publishers import digest
        files = synthetic.inputs()
        files["e2m01"] = files.pop("e2m04")
        def verify(key, raw, now):
            return dict(issued=now, expires=now + DAY, sha256=digest(raw),
                        number=7, requires_leaf=key == "e2m01")
        now = ATTEMPT + 120
        with patch("refresh.APPROVED", (synthetic.policy(files),)), contextlib.redirect_stdout(io.StringIO()):
            with self.assertRaisesRegex(Refused, "incomplete publisher set"):
                refresh(self.folder.parent / "other", "e2m01", files.__getitem__, verify, lambda: now)
            with patch.object(scope, "LEAF", hashlib.sha256(leaf()).hexdigest()):
                refresh(self.folder, "e2m01", files.__getitem__, verify, lambda: now, retry_leaf=leaf())
                with self.assertRaises(Refused):
                    refresh(self.folder, "e2m01", self.fail, verify, lambda: now + 1, retry_leaf=leaf())
            with Store(self.folder) as store:
                self.assertEqual(store.last, now)
                self.assertEqual(len(store.snapshots), 1)


class InterruptedErrorForTest(Exception):
    pass
