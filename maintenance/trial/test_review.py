import unittest

from publishers import digest
from review import Policy, evaluate, compare, restore
from state import DAY, Refused


class Review(unittest.TestCase):
    def setUp(self):
        self.now = 100 * DAY
        self.files = dict(rootca3=b"root", e2m03=b"issuer", apple=b"apple",
                          apple_policy=b"ct", amazon_policy=b"terms", schema=b"schema")
        self.pins = {key: digest(data) for key, data in self.files.items()
                     if key not in ("rootca3", "e2m03")}

    def proof(self, age=0, number=3, issued=None, raw=None):
        def crl(role, data, now):
            return dict(issued=now - 100 if issued is None else issued,
                        expires=now + 60, number=number, sha256=digest(data))
        return evaluate(raw or self.files, self.now, Policy(self.pins, self.now - age), crl)

    def test_publication_is_authenticated_separately(self):
        self.proof(7 * DAY)
        for age in (-1, 7 * DAY + 1):
            with self.assertRaises(Refused):
                self.proof(age)
        for key in self.pins:
            with self.assertRaises(Refused):
                self.proof(raw={**self.files, key: b"changed"})
        with self.assertRaises(Refused):
            evaluate(self.files, self.now, None, lambda *_: self.fail("no review"))

    def test_wrong_age_and_missing_inputs(self):
        for when in (self.now - DAY, self.now + 1):
            with self.assertRaises(Refused):
                self.proof(issued=when)
        for key in self.files:
            with self.assertRaises(Refused):
                self.proof(raw={k: v for k, v in self.files.items() if k != key})

    def test_equal_serial_needs_same_bytes_and_no_time_rollback(self):
        previous = self.proof()
        compare(previous, self.proof())
        for candidate in (self.proof(number=2), self.proof(age=1), self.proof(issued=self.now - 101),
                          self.proof(raw={**self.files, "rootca3": b"different"})):
            with self.assertRaises(Refused):
                compare(previous, candidate)

    def test_corrupt_or_stale_snapshot_never_becomes_usable(self):
        item = self.proof()
        self.assertEqual(set(restore(item, self.now)), {"rootca3", "e2m03", "apple"})
        with self.assertRaises(Refused):
            restore(item, self.now + 60)
        item["data"]["e2m03"] = "YXNk"
        with self.assertRaises(Refused):
            restore(item, self.now)
