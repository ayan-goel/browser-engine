"""Synthetic lists only. No publisher data or clock reads."""
from dataclasses import replace
import unittest

from ct_freshness import MAX_AGE, Checked, Revision, follows, fresh, revision, well_formed
from publishers import digest, url
from state import DAY, Refused
from synthetic import ct_list

NOW = 100 * DAY
HELD = Checked(url("apple"), digest(b"held"), 525, 33, NOW)


class Freshness(unittest.TestCase):
    def test_seven_days_from_the_request_and_no_longer(self):
        self.assertEqual(MAX_AGE, 604800)
        for age, good in ((0, True), (MAX_AGE - 1, True), (MAX_AGE, False), (MAX_AGE + 1, False),
                          (-1, False)):
            self.assertEqual(fresh(HELD, NOW + age), good, age)
        for value in (True, None, float(NOW), str(NOW), -1, 2**63):
            self.assertFalse(fresh(HELD, value))
            self.assertFalse(well_formed(replace(HELD, fetched=value)))

    def test_versions_come_only_from_canonical_fields(self):
        self.assertEqual(revision(ct_list(525, 33)), Revision(525, 33))
        self.assertEqual(revision(b'{"version":525,"assetVersion":33}'), Revision(525, 33))
        for version in ('"0525"', '"525.0"', '" 525"', '"1.0.0b"', '"+5"', '"\\u0665"', '""', '"0"',
                        "0", "-1", "525.0", "true", "null", "[]", '"' + "9" * 19 + '"', str(2**63)):
            with self.subTest(version=version), self.assertRaises(Refused):
                revision(f'{{"version":{version},"assetVersion":33}}'.encode())
        for asset in ('"33"', "33.0", "0", "true", "null"):
            with self.subTest(asset=asset), self.assertRaises(Refused):
                revision(f'{{"version":"525","assetVersion":{asset}}}'.encode())
        for raw in (b"", b"[]", b"{}", b'{"version":"525"}', b"\xff", b"[" * 200000,
                    b'{"version":"1","version":"525","assetVersion":33}'):
            with self.subTest(raw=raw[:20]), self.assertRaises(Refused):
                revision(raw)

    def test_no_lower_version_and_no_second_list_for_one_version(self):
        other = digest(b"new")
        for change, good in (
            ({}, True),
            ({"fetched": NOW + DAY}, True),
            ({"version": 526, "sha256": other}, True),
            ({"version": 526, "asset_version": 34, "sha256": other}, True),
            ({"sha256": other}, False),
            ({"asset_version": 34, "sha256": other}, False),
            ({"version": 524, "sha256": other}, False),
            ({"version": 524, "asset_version": 34, "sha256": other}, False),
            ({"version": 526, "asset_version": 32, "sha256": other}, False),
            ({"version": 526}, False),
            ({"fetched": NOW - 1}, False),
        ):
            with self.subTest(change=change):
                self.assertEqual(follows(HELD, replace(HELD, **change)), good)
