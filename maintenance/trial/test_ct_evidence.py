"""Synthetic publication claims. No publisher data or clock reads."""

from dataclasses import replace
import unittest

from ct_evidence import AppleClaim, Gap, publication_gap
from publishers import LIMIT, digest
from state import DAY


NOW = 100 * DAY
OLDEST = NOW - 7 * DAY
LIST = b'{"version":525,"assetVersion":33,"operators":[]}'
SOURCE = b"synthetic detached text"
CLAIM = AppleClaim(digest(LIST), digest(SOURCE), OLDEST, NOW)


class PublicationTests(unittest.TestCase):
    def test_no_local_metadata_can_authenticate_the_list(self):
        for record in (None, digest(LIST), NOW, {"published": NOW}, {"authenticated": True}):
            self.assertEqual(publication_gap(LIST, SOURCE, record, NOW), Gap.INVALID_CLAIM)

        # Even an exact local transcription of invented metadata has no authority.
        for data in (LIST, b'{"timestamp":8640000}', b'{"temporal_interval":{"start":8640000}}'):
            for source in (SOURCE, b"Last-Modified: synthetic", digest(data).encode()):
                claim = AppleClaim(digest(data), digest(source), NOW, NOW)
                self.assertEqual(publication_gap(data, source, claim, NOW), Gap.UNAUTHENTICATED)

    def test_byte_identity_includes_whitespace_and_detached_source(self):
        self.assertEqual(publication_gap(LIST + b" ", SOURCE, CLAIM, NOW), Gap.LIST_MISMATCH)
        self.assertEqual(publication_gap(LIST, SOURCE + b" ", CLAIM, NOW), Gap.SOURCE_MISMATCH)
        alias = replace(CLAIM, source_sha256=digest(LIST))
        self.assertEqual(publication_gap(LIST, LIST, alias, NOW), Gap.INVALID_CLAIM)

    def test_each_byte_input_is_bounded_before_hashing(self):
        for size in (1, LIMIT - 1, LIMIT):
            raw = b"x" * size
            as_list = replace(CLAIM, list_sha256=digest(raw))
            as_source = replace(CLAIM, source_sha256=digest(raw))
            self.assertEqual(publication_gap(raw, SOURCE, as_list, NOW), Gap.UNAUTHENTICATED)
            self.assertEqual(publication_gap(LIST, raw, as_source, NOW), Gap.UNAUTHENTICATED)
        for raw in (None, "", b"", bytearray(LIST), b"x" * (LIMIT + 1)):
            self.assertEqual(publication_gap(raw, SOURCE, CLAIM, NOW), Gap.INVALID_BYTES)
            self.assertEqual(publication_gap(LIST, raw, CLAIM, NOW), Gap.INVALID_BYTES)

    def test_only_canonical_sha256_fields(self):
        for field in ("list_sha256", "source_sha256"):
            for value in (None, 1, b"a" * 64, "A" * 64, "g" * 64, "a" * 63, "a" * 65):
                claim = replace(CLAIM, **{field: value})
                self.assertEqual(publication_gap(LIST, SOURCE, claim, NOW), Gap.INVALID_CLAIM)

    def test_strict_whole_seconds(self):
        for value in (True, False, None, str(NOW), float(NOW), -1, 2**63):
            for field in ("earliest", "latest"):
                claim = replace(CLAIM, **{field: value})
                self.assertEqual(publication_gap(LIST, SOURCE, claim, NOW), Gap.INVALID_CLAIM)
            self.assertEqual(publication_gap(LIST, SOURCE, CLAIM, value), Gap.INVALID_CLAIM)
        for value in (0, 1, 2**63 - 2, 2**63 - 1):
            claim = replace(CLAIM, earliest=value, latest=value)
            self.assertEqual(publication_gap(LIST, SOURCE, claim, value), Gap.UNAUTHENTICATED)

    def test_every_possible_publication_second_must_fit(self):
        for start, end, expected in (
            (OLDEST - 1, NOW, Gap.OUTSIDE_WINDOW),
            (OLDEST, OLDEST, Gap.UNAUTHENTICATED),
            (OLDEST, NOW, Gap.UNAUTHENTICATED),
            (OLDEST + 1, NOW - 1, Gap.UNAUTHENTICATED),
            (NOW, NOW, Gap.UNAUTHENTICATED),
            (NOW, NOW + 1, Gap.OUTSIDE_WINDOW),
            (NOW, NOW - 1, Gap.INVALID_CLAIM),
        ):
            with self.subTest(start=start, end=end):
                claim = replace(CLAIM, earliest=start, latest=end)
                self.assertEqual(publication_gap(LIST, SOURCE, claim, NOW), expected)
        self.assertEqual(publication_gap(LIST, SOURCE, CLAIM, NOW + 1), Gap.OUTSIDE_WINDOW)

    def test_unchanged_list_cannot_gain_a_later_date_or_different_source(self):
        self.assertEqual(publication_gap(LIST, SOURCE, CLAIM, NOW, previous=CLAIM),
                         Gap.UNAUTHENTICATED)
        for prior in (
            replace(CLAIM, earliest=OLDEST - 1),
            replace(CLAIM, latest=NOW - 1),
            replace(CLAIM, source_sha256=digest(b"other")),
            AppleClaim(digest(LIST), digest(b"old source"), 0, OLDEST - 1),
        ):
            self.assertEqual(publication_gap(LIST, SOURCE, CLAIM, NOW, previous=prior),
                             Gap.AMBIGUOUS_REVISION)

    def test_one_statement_cannot_identify_two_revisions(self):
        prior = AppleClaim(digest(b"prior"), digest(SOURCE), 0, OLDEST - 1)
        self.assertEqual(publication_gap(LIST, SOURCE, CLAIM, NOW, previous=prior),
                         Gap.AMBIGUOUS_REVISION)

    def test_distinct_revisions_require_strict_separation_even_after_expiry(self):
        old = AppleClaim(digest(b"prior"), digest(b"old source"), 0, OLDEST - 1)
        self.assertEqual(publication_gap(LIST, SOURCE, CLAIM, NOW, previous=old),
                         Gap.UNAUTHENTICATED)
        for end in (OLDEST, OLDEST + 1, NOW, NOW + 1):
            prior = replace(old, latest=end)
            self.assertEqual(publication_gap(LIST, SOURCE, CLAIM, NOW, previous=prior),
                             Gap.AMBIGUOUS_REVISION)
        for prior in ({}, replace(old, earliest=NOW), replace(old, latest=True)):
            self.assertEqual(publication_gap(LIST, SOURCE, CLAIM, NOW, previous=prior),
                             Gap.INVALID_CLAIM)
