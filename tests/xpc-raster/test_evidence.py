"""Synthetic signing and embedding checks. Never launch an altered package."""
import unittest

from evidence import check_embedding, check_pair, check_signer


class EvidenceTests(unittest.TestCase):
    def setUp(self):
        self.build = "12345678-1234-4ABC-8DEF-0123456789AB"
        self.client = "local.browser-engine.xpc-raster-" + self.build
        self.digest = "0123456789abcdef0123456789abcdef01234567"
        self.app = {"CFBundleIdentifier": self.client, "StudyBuild": self.build,
                    "NestedCDHash": self.digest}
        self.service = {"CFBundleIdentifier": self.client + ".renderer",
                        "ClientBuild": self.build}

    def pair(self):
        check_pair(self.build, self.app, self.service, self.digest)

    def test_development_requires_complete_independent_pair(self):
        expected = ("A" * 40, "A1B2C3D4E5")
        signed = dict(DevelopmentLeaf=expected[0], DevelopmentTeam=expected[1])
        check_signer(signed, expected)
        check_signer({}, None)
        for fields, pair in [(signed, None), ({}, expected), (signed, ("B" * 40, expected[1])),
                             (signed, (expected[0], "Z1B2C3D4E5")),
                             (dict(DevelopmentLeaf=expected[0]), None),
                             (dict(DevelopmentTeam=expected[1]), expected),
                             (dict(signed, DevelopmentLeaf="0" * 40), ("0" * 40, expected[1]))]:
            with self.assertRaises(ValueError):
                check_signer(fields, pair)

    def test_exact_pair(self):
        self.pair()

    def test_missing_or_changed_signed_field(self):
        for role in (self.app, self.service):
            for key in list(role):
                with self.subTest(key=key):
                    saved = role.pop(key)
                    with self.assertRaises(ValueError):
                        self.pair()
                    role[key] = "0" * len(saved)
                    with self.assertRaises(ValueError):
                        self.pair()
                    role[key] = saved

    def test_matching_but_invalid_pin(self):
        for digest in ("0" * 39, "0" * 41, "g" * 40):
            self.app["NestedCDHash"] = self.digest = digest
            with self.assertRaises(ValueError):
                self.pair()

    def test_one_exact_embedded_guest_in_service_only(self):
        guest = b"\0asm\x01\0\0\0test"
        check_embedding(guest, b"client", b"prefix" + guest + b"suffix")
        for client, service in ((guest, guest), (b"client", guest[:-1]), (b"client", guest * 2)):
            with self.assertRaises(ValueError):
                check_embedding(guest, client, service)


if __name__ == "__main__":
    unittest.main()
