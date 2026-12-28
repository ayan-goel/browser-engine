"""Signed controls for the one reviewed M01 distribution point."""
import subprocess
import sys
import unittest
from unittest.mock import patch

import issuers
from signing_cases import reasoned

URI = "http://crl.e2m01.amazontrust.com/e2m01.crl"
POINT = "fullname=URI:" + URI
EXT = "issuingDistributionPoint=critical,@idp"


class Scope(unittest.TestCase):
    def setUp(self):
        if sys.platform == "linux":
            tool = "/usr/bin/openssl"
            version = subprocess.check_output([tool, "version"], env={"OPENSSL_CONF": "/dev/null"})
            override = patch.object(issuers, "_TOOL", (tool, version))
            override.start()
            self.addCleanup(override.stop)

    def test_direct_named_list_covers_end_entities(self):
        for point in (POINT, POINT + "\nonlyuser=TRUE"):
            for reasons in ([], ["superseded"]):
                with self.subTest(point=point, reasons=reasons):
                    record = reasoned(reasons, EXT, point=point)
                    self.assertEqual(record["number"], 7)
                    self.assertIs(record["requires_leaf"], True)

    def test_other_scopes_and_issuers_stay_closed(self):
        for point in (POINT + "x", POINT + ",URI:http://a.test/x", POINT + "\nonlyCA=TRUE",
                      POINT + "\nindirectCRL=TRUE", POINT + "\nonlysomereasons=keyCompromise",
                      "onlyuser=TRUE", POINT.replace("http:", "https:")):
            with self.subTest(point=point), self.assertRaisesRegex(ValueError, "profile"):
                reasoned([], EXT, point=point)
        for role in ("rootca3", "e2m03", "e2m04"):
            with self.subTest(role=role), self.assertRaisesRegex(ValueError, "profile"):
                reasoned([], EXT, point=POINT, role=role)
        with self.assertRaisesRegex(ValueError, "profile"):
            reasoned([], "issuingDistributionPoint=@idp", point=POINT)

    def test_only_canonical_complete_fields_can_name_a_scope(self):
        import scope
        for bad in (b"", b"\x30\x80", b"\x30\x81\x01a", b"\x30\x02a", b"\x30\x00\x00",
                    b"\x30\x82\x00\x80" + b"a"*128):
            with self.assertRaises(ValueError):
                scope.Cursor(bad).only(48)
        for n in range(len(scope.DIRECT)):
            with self.assertRaises(ValueError):
                scope.Cursor(scope.DIRECT[:n]).only(48)

    def test_exact_scope_is_required_even_when_display_looks_right(self):
        import scope
        header = [None] * 8 + ["X509v3 Issuing Distribution Point: critical", "Full Name:", "URI:" + URI]
        self.assertEqual(scope.check_display(header, False), [None] * 8)
        with self.assertRaises(ValueError):
            scope.check_display(header, True)
        with self.assertRaises(ValueError):
            scope.check_display(header + ["Only CA Certificates"], False)
