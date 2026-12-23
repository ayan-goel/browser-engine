"""Synthetic local reviews exercise the gate without supplying publisher authority."""

from copy import deepcopy
from dataclasses import asdict, replace
import json
import unittest

from publishers import TARGETS, digest
from review import APPROVED, compare, evaluate
from snapshots import restore
from state import DAY, Refused
from synthetic import policy


NOW = 100 * DAY
OLDEST = NOW - 7 * DAY
FILES = {key: key.encode() for key in TARGETS}


def verify(role, data, now):
    return dict(issued=NOW, expires=NOW + 60, sha256=digest(data), number=1)


class Window(unittest.TestCase):
    def setUp(self):
        self.review = policy(FILES, OLDEST, NOW)
        self.reviews = (self.review,)

    def test_round_trip_preserves_full_interval_until_first_uncertain_second(self):
        item = evaluate(FILES, NOW, self.reviews, verify)
        saved = json.loads(json.dumps([item]))
        self.assertEqual(saved[0]["claim"], asdict(self.review.claim))
        self.assertEqual(restore(saved, lambda: NOW, self.reviews, verify),
                         {k: FILES[k] for k in ("apple", "rootca3", "e2m03")})
        with self.assertRaises(Refused):
            restore(saved, lambda: NOW + 1, self.reviews, verify)
        for start, end in ((OLDEST - 1, NOW), (OLDEST, NOW + 1), (NOW, NOW - 1)):
            with self.subTest(start=start, end=end), self.assertRaises(Refused):
                evaluate(FILES, NOW, (policy(FILES, start, end),), verify)

    def test_expiry_during_issuer_checks_blocks_return(self):
        for review, end in [(self.review, NOW + 1), (policy(FILES, NOW, NOW), NOW + 60),
                            (self.review, NOW - 1), (self.review, False)]:
            reviews = (review,)
            saved = [evaluate(FILES, NOW, reviews, verify)]
            clock = iter([NOW, end])
            with self.subTest(end=end), self.assertRaises(Refused):
                restore(saved, lambda: next(clock), reviews, verify)
            self.assertEqual(list(clock), [])

    def test_boundaries_start_and_end_on_two_sides_of_verification(self):
        saved = [evaluate(FILES, NOW, self.reviews, verify)]
        order = []

        def clock():
            order.append("clock")
            return NOW

        def audit(*args):
            order.append(args[0])
            return verify(*args)

        restore(saved, clock, self.reviews, audit)
        self.assertEqual(order, ["clock", "rootca3", "e2m03", "rootca3", "e2m03", "clock"])

    def test_no_implicit_review_or_ambiguous_permission(self):
        self.assertIsNone(APPROVED)
        reused = policy({**FILES, "apple": b"another"}, NOW, NOW)
        for reviews in (None, (), (None,), self.reviews * 2, (self.review, reused)):
            with self.assertRaises(Refused):
                evaluate(FILES, NOW, reviews, verify)
        item = evaluate(FILES, NOW, self.reviews, verify)
        for field in ("provenance", "apple_reuse", "amazon_reuse"):
            for value in (None, True, "", "   "):
                bad = replace(self.review, **{field: value})
                with self.subTest(field=field, value=value), self.assertRaises(Refused):
                    evaluate(FILES, NOW, (bad,), verify)
                with self.assertRaises(Refused):
                    restore([item], lambda: NOW, (bad,), verify)

    def test_malformed_endpoints_and_clock_never_coerce_to_seconds(self):
        item = evaluate(FILES, NOW, self.reviews, verify)
        for field in ("earliest", "latest"):
            for value in (None, -1, 2**63, True, str(NOW), float(item["claim"][field])):
                bad = replace(self.review.claim, **{field: value})
                with self.subTest(field=field, value=value), self.assertRaises(Refused):
                    evaluate(FILES, NOW, (replace(self.review, claim=bad),), verify)
                changed = deepcopy(item)
                changed["claim"][field] = value
                with self.assertRaises(Refused):
                    restore([changed], lambda: NOW, self.reviews, verify)
        for value in (True, float(NOW), None, -1, 2**63):
            with self.assertRaises(Refused):
                evaluate(FILES, value, self.reviews, verify)
            with self.assertRaises(Refused):
                restore([item], lambda: value, self.reviews, verify)

    def test_untrusted_record_shape_and_ambiguous_encoding(self):
        item = evaluate(FILES, NOW, self.reviews, verify)
        for key, value in (("checked", float(NOW)), ("checked", NOW + 1),
                           ("pins", []), ("data", None), ("claim", {"latest": NOW}),
                           ("claim", {**item["claim"], "published": NOW})):
            with self.subTest(key=key), self.assertRaises(Refused):
                restore([{**item, key: value}], lambda: NOW, self.reviews, verify)
        with self.assertRaises(Refused):
            restore([None], lambda: NOW, self.reviews, verify)
        # Nonzero padding bits can decode to the same bytes as a canonical list.
        self.assertEqual(item["data"]["apple"], "YXBwbGU=")
        for value in ("YXBwbGV=", "!", "", None):
            changed = deepcopy(item)
            changed["data"]["apple"] = value
            with self.assertRaises(Refused):
                restore([changed], lambda: NOW, self.reviews, verify)

    def test_exact_statement_list_and_review_required_on_both_paths(self):
        item = evaluate(FILES, NOW, self.reviews, verify)
        for bad in (
            replace(self.review, source=b"changed"),
            replace(self.review, source=bytearray(self.review.source)),
            policy(FILES, OLDEST, NOW, FILES["apple"]),
            replace(self.review, claim=replace(self.review.claim, list_sha256=digest(b"other"))),
            replace(self.review, pins={"apple": self.review.claim.list_sha256}),
        ):
            with self.assertRaises(Refused):
                evaluate(FILES, NOW, (bad,), verify)
            with self.assertRaises(Refused):
                restore([item], lambda: NOW, (bad,), verify)
        for key in self.review.pins:
            bad = replace(self.review, pins={**self.review.pins, key: digest(b"other")})
            with self.assertRaises(Refused):
                restore([item], lambda: NOW, (bad,), verify)

    def test_replay_requires_identical_claim_or_strictly_new_publication(self):
        prior = policy(FILES, NOW - 10, NOW - 5)
        old = evaluate(FILES, NOW, (prior,), verify)
        compare(old, deepcopy(old))
        changed = {**FILES, "apple": b"new"}
        for candidate in (
            policy(FILES, NOW - 10, NOW - 4),
            policy(FILES, NOW - 9, NOW - 5),
            policy(FILES, NOW - 4, NOW, b"other"),
            policy(changed, NOW - 4, NOW),
            policy(changed, NOW - 5, NOW, b"other"),
            policy(changed, NOW - 6, NOW, b"other"),
            policy(changed, NOW - 15, NOW - 12, b"other"),
        ):
            files = FILES if candidate.pins == prior.pins else changed
            new = evaluate(files, NOW, (candidate,), verify)
            with self.subTest(claim=candidate.claim), self.assertRaises(Refused):
                compare(old, new)
        later = policy(changed, NOW - 4, NOW, b"other")
        new = evaluate(changed, NOW, (later,), verify)
        compare(old, new)
        with self.assertRaises(Refused):
            compare(new, old)
