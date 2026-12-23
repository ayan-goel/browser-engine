"""Synthetic signing and embedding checks. Never launch an altered package."""
import unittest

from evidence import check_embedding, check_pair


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
