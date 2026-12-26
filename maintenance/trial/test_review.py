"""Synthetic local reviews exercise the gate without supplying real approval."""
from copy import deepcopy
from dataclasses import replace
import json
import unittest

from ct_freshness import MAX_AGE, Revision
from publishers import digest, url
from review import APPROVED, compare, evaluate, reviewed
from snapshots import restore
from state import DAY, Refused
from synthetic import ct_list, inputs, policy

NOW = 100 * DAY
FILES = inputs()


def verify(role, data, now):
    return dict(issued=NOW, expires=NOW + DAY, number=3, sha256=digest(data))


def times(apple, lists):
    return {"apple": apple, "rootca3": lists, "e2m04": lists}


class Review(unittest.TestCase):
    def setUp(self):
        self.review = policy(FILES)
        self.reviews = (self.review,)

    def proof(self, files=FILES, fetched=NOW, now=NOW, reviews=None, crl=verify, lists=None):
        # The CT list and both revocation lists have times of their own.
        lists = now if lists is None else lists
        return evaluate(files, times(fetched, lists), "e2m04", now, reviews or (policy(files),), crl)

    def test_the_one_real_review_is_well_formed_and_none_is_implied(self):
        # Changing this review needs a new fetch, a new reading and this line.
        self.assertEqual(digest(repr(APPROVED).encode()), "f8b329e3efbdaab1fe9951bc1d1b3d201baab26c9a206f81323ccbbf5fbb710f")
        self.assertEqual(len(reviewed(APPROVED)), 1)
        silent = lambda *_: self.fail("no review")
        clash = policy(inputs(operators=[1]))
        wrong = (None, (), (None,), [self.review], self.reviews * 2, (self.review, clash),
                 (self.review,) * 4)
        for reviews in wrong:
            with self.assertRaises(Refused):
                evaluate(FILES, times(NOW, NOW), "e2m04", NOW, reviews, silent)
        for field in ("receipt", "apple_reuse", "amazon_reuse"):
            for value in (None, True, "", "   "):
                with self.subTest(field=field, value=value), self.assertRaises(Refused):
                    self.proof(reviews=(replace(self.review, **{field: value}),))

    def test_review_must_match_bytes_and_versions_but_cannot_date_them(self):
        self.assertNotIn("fetched", self.review.__dataclass_fields__)
        for bad in (Revision(526, 33), Revision(525, 34), Revision("525", 33), None):
            with self.assertRaises(Refused):
                self.proof(reviews=(replace(self.review, revision=bad),))
        for name in self.review.pins:
            with self.subTest(name=name), self.assertRaises(Refused):
                self.proof({**FILES, name: ct_list(526)}, reviews=self.reviews)
        for name in FILES:
            with self.assertRaises(Refused):
                self.proof({k: v for k, v in FILES.items() if k != name}, reviews=self.reviews)

    def test_check_time_is_required_recent_and_not_in_the_future(self):
        self.assertEqual(self.proof(fetched=NOW - MAX_AGE + 1)["ct"], {
            "url": url("apple"), "sha256": digest(FILES["apple"]), "version": 525,
            "asset_version": 33, "fetched": NOW - MAX_AGE + 1})
        for value in (NOW - MAX_AGE, NOW + 1, None, True, float(NOW), str(NOW), -1):
            with self.subTest(value=value), self.assertRaises(Refused):
                self.proof(fetched=value)

    def test_a_list_expires_at_every_use(self):
        saved = json.loads(json.dumps([self.proof(fetched=NOW - MAX_AGE + 10)]))
        self.assertEqual(restore(saved, lambda: NOW + 9, self.reviews, verify),
                         {k: FILES[k] for k in ("apple", "rootca3", "e2m04")})
        for start, end in ((NOW + 10, NOW + 10), (NOW + 9, NOW + 10), (NOW + 9, NOW + 8),
                           (NOW - 1, NOW - 1), (NOW, False)):
            clock = iter((start, end))
            with self.subTest(start=start, end=end), self.assertRaises(Refused):
                restore(saved, lambda: next(clock), self.reviews, verify)

    def test_clock_surrounds_both_issuer_checks(self):
        saved, order = [self.proof()], []

        def audit(*args):
            order.append(args[0])
            return verify(*args)

        restore(saved, lambda: order.append("clock") or NOW, self.reviews, audit)
        self.assertEqual(order, ["clock", "rootca3", "e2m04", "rootca3", "e2m04", "clock"])

    def test_a_list_counts_until_its_own_expiry_but_only_for_a_day_after_our_fetch(self):
        # A root may sign its list monthly. Its age alone refuses nothing.
        old = lambda *a: {**verify(*a), "issued": NOW - 40 * DAY, "expires": NOW + 5 * DAY}
        saved = [self.proof(crl=old)]
        self.assertEqual(saved[0]["rootca3"]["fetched"], NOW)
        restore(saved, lambda: NOW + DAY - 1, self.reviews, old)
        with self.assertRaisesRegex(Refused, "CRL lifetime"):
            restore(saved, lambda: NOW + DAY, self.reviews, old)
        for value in (NOW - DAY, NOW + 1, None, True, float(NOW), -1):
            with self.subTest(value=value), self.assertRaises(Refused):
                evaluate(FILES, times(NOW, value), "e2m04", NOW, self.reviews, old)
        # The signed expiry still wins when it comes first.
        soon = lambda *a: {**verify(*a), "expires": NOW + 60}
        saved = [self.proof(crl=soon)]
        restore(saved, lambda: NOW + 59, self.reviews, soon)
        with self.assertRaisesRegex(Refused, "CRL lifetime"):
            restore(saved, lambda: NOW + 60, self.reviews, soon)
        # Every kept list needs a time, and no other file may bring one.
        for bad in ({"apple": NOW}, {**times(NOW, NOW), "schema": NOW}, {}):
            with self.assertRaisesRegex(Refused, "incomplete"):
                evaluate(FILES, bad, "e2m04", NOW, self.reviews, old)

    def test_a_refetched_list_renews_its_day_and_an_older_fetch_never_replaces_it(self):
        crl = lambda *a: {**verify(*a), "issued": NOW - 9}
        old = self.proof(fetched=NOW - 5, now=NOW - 1, crl=crl)
        compare(old, self.proof(crl=crl))
        new = self.proof(crl=crl, lists=NOW - 2)
        with self.assertRaisesRegex(Refused, "CRL rollback"):
            compare(old, new)
        with self.assertRaisesRegex(Refused, "later than its snapshot"):
            late = deepcopy(old)
            late["e2m04"]["fetched"] = NOW
            restore([late], lambda: NOW, self.reviews, crl)

    def test_issuer_limits_are_unchanged(self):
        for change in ({"issued": NOW + 1}, {"expires": NOW}, {"number": -1},
                       {"sha256": digest(b"other")}):
            with self.subTest(change=change), self.assertRaises(Refused):
                self.proof(crl=lambda *a: {**verify(*a), **change})
        old = self.proof(crl=lambda *a: {**verify(*a), "issued": NOW - 5})
        for change in ({"number": 2}, {"issued": NOW - 6}, {"issued": NOW}):
            new = self.proof(crl=lambda *a: {**verify(*a), "issued": NOW - 5, **change})
            with self.subTest(change=change), self.assertRaises(Refused):
                compare(old, new)

    def test_replacement_is_a_later_check_of_no_older_list(self):
        def crl(*args):
            return {**verify(*args), "issued": NOW - 9}

        old = self.proof(fetched=NOW - 5, now=NOW - 1, crl=crl)
        for files, good in ((FILES, True), (inputs(526), True), (inputs(526, 34), True),
                            (inputs(524, 34), False), (inputs(526, 32), False),
                            (inputs(operators=[1]), False)):
            new = self.proof(files, crl=crl)
            with self.subTest(files=files["apple"]):
                if good:
                    compare(old, new)
                else:
                    with self.assertRaisesRegex(Refused, "CT rollback"):
                        compare(old, new)
        # The new request must start after the held set was last checked.
        with self.assertRaisesRegex(Refused, "CT rollback"):
            compare(old, self.proof(fetched=NOW - 2, crl=crl))

    def test_untrusted_record_fields_are_refused(self):
        item = self.proof()
        for field, value in (("url", "https://valid.apple.com/other"), ("sha256", digest(b"x")),
                             ("version", 526), ("version", "525"), ("asset_version", 34),
                             ("fetched", NOW + 1), ("fetched", None), ("published", NOW)):
            changed = deepcopy(item)
            changed["ct"][field] = value
            with self.subTest(field=field, value=value), self.assertRaises(Refused):
                restore([changed], lambda: NOW + 2, self.reviews, verify)
        old_format = {k: v for k, v in item.items() if k != "ct"} | {"claim": {}}
        for bad in (old_format, None, {**item, "pins": []}, {**item, "checked": float(NOW)},
                    {**item, "data": None}):
            with self.assertRaises(Refused):
                restore([bad], lambda: NOW, self.reviews, verify)

    def test_only_canonical_saved_bytes(self):
        text = self.proof()["data"]["rootca3"]
        self.assertEqual(text, "e30=")
        # Nonzero padding bits decode to the same bytes as the saved form.
        for value in ("e31=", "!", "", None, "YXNk"):
            changed = self.proof()
            changed["data"]["rootca3"] = value
            with self.subTest(value=value), self.assertRaises(Refused):
                restore([changed], lambda: NOW, self.reviews, verify)
