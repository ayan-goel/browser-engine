"""Replay pinned CRLs at their synthetic clock without selecting a browser path."""

import hashlib
import json
import subprocess
import sys
import unittest
from pathlib import Path
from unittest.mock import patch

if __package__:
    from . import issuers
else:
    import issuers


BASE = Path(__file__).resolve().parents[2]
FIXTURES = BASE / "tests/mac-crypto/fixtures"
ISSUED = 1798761600
DAY = 86400
LIMIT = 4 * 1024 * 1024


def fixture(name):
    return (FIXTURES / (name + ".der")).read_bytes()


class IssuerTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.pins = {}
        for line in (FIXTURES.parent / "SHA256SUMS").read_text().splitlines():
            digest, relative = line.split()
            path = BASE / relative
            if hashlib.sha256(path.read_bytes()).hexdigest() != digest:
                raise ValueError("fixture manifest mismatch")
            cls.pins[path.stem] = (path, digest)

    def setUp(self):
        # The Linux comparison must never become a fallback for the Mac command.
        if sys.platform == "linux":
            binary = "/usr/bin/openssl"
            version = subprocess.check_output([binary, "version"], env={"OPENSSL_CONF": "/dev/null"})
            self.assertTrue(version.startswith(b"OpenSSL 3."))
            tool = patch.object(issuers, "_TOOL", (binary, version))
            tool.start()
            self.addCleanup(tool.stop)

    def check(self, name="issuer-list", now=ISSUED, signer="issuer", raw=None):
        # Replace the entire pin in the test process only. The caller has no
        # trust, command or fixture override in the maintenance interface.
        with patch.object(issuers, "_PINS", {"e2m03": self.pins[signer]}):
            data = fixture(name) if raw is None else raw
            return issuers.check_crl("e2m03", data, now)

    def test_both_signatures_and_exact_fields(self):
        for signer in ("issuer", "root"):
            name = signer + "-list"
            result = self.check(name, signer=signer)
            self.assertEqual(json.loads(json.dumps(result)), {
                "issued": ISSUED, "expires": ISSUED + 2 * DAY,
                "number": 2, "sha256": self.pins[name][1],
            })
        # A list revoking the fixture leaf is still authentic. Staging cannot
        # answer whether webpki will admit a certificate on a selected path.
        self.assertEqual(self.check("revoked")["sha256"], self.pins["revoked"][1])

    def test_signed_boundaries(self):
        self.assertEqual(self.check("future", ISSUED + 1)["issued"], ISSUED + 1)
        self.assertEqual(self.check("short", ISSUED + 59)["expires"], ISSUED + 60)
        self.assertEqual(self.check(now=ISSUED + DAY - 1)["issued"], ISSUED)
        for name, offset in (("future", 0), ("issuer-list", -1), ("short", 60),
                             ("short", 61), ("issuer-list", DAY), ("root-list", DAY + 1)):
            signer = "root" if name == "root-list" else "issuer"
            with self.subTest(name=name, offset=offset), self.assertRaises(ValueError):
                self.check(name, ISSUED + offset, signer)

    def test_untrusted_signatures_and_framing(self):
        good = fixture("issuer-list")
        for data in (fixture("wrong-key"), fixture("root-list"), good[:-1],
                     good[:-1] + bytes([good[-1] ^ 1]), good + b"\0", good * 2, b"bad"):
            with self.subTest(size=len(data)), self.assertRaises(ValueError):
                self.check(raw=data)

    def test_actual_roles_and_changed_pins(self):
        self.assertEqual(set(issuers._PINS), {"rootca3", "e2m03"})
        for role, subject in (("rootca3", "CN=Amazon Root CA 3,O=Amazon,C=US"),
                              ("e2m03", "CN=Amazon ECDSA 256 M03,O=Amazon,C=US")):
            pin = issuers._PINS[role]
            self.assertEqual(issuers._issuer(pin, ISSUED)[1], subject)
            with self.assertRaises(ValueError):
                issuers.check_crl(role, fixture("issuer-list"), ISSUED)
            for at in (0, 4102444800):
                with self.assertRaises(ValueError):
                    issuers._issuer(pin, at)
            with self.assertRaises(ValueError):
                issuers._issuer((self.pins["issuer"][0], pin[1]), ISSUED)
        with self.assertRaises(ValueError):
            self.check(signer="leaf")

    def test_input_refusal_precedes_tool(self):
        with patch.object(subprocess, "run") as run:
            for role in ("issuer", "../rootca3", [], None):
                with self.assertRaises(ValueError):
                    issuers.check_crl(role, fixture("issuer-list"), ISSUED)
            for raw in (b"", "DER", bytearray(b"a"), bytes(LIMIT), bytes(LIMIT + 1)):
                with self.assertRaises(ValueError):
                    self.check(raw=raw)
            for now in (-1, True, float(ISSUED), None):
                with self.assertRaises(ValueError):
                    self.check(now=now)
            run.assert_not_called()
        with self.assertRaises(ValueError):
            self.check(raw=fixture("issuer-list").ljust(LIMIT - 1, b"\0"))

    def test_command_failure_is_terminal(self):
        for error in (OSError(), subprocess.TimeoutExpired("openssl", 10)):
            with patch.object(subprocess, "run", side_effect=error), self.assertRaises(ValueError):
                self.check()
        with patch.object(subprocess, "run", return_value=subprocess.CompletedProcess(
                [], 0, b"OpenSSL 1.1.1\n", b"")), self.assertRaises(ValueError):
            self.check()

    def test_zero_exit_is_insufficient(self):
        run = subprocess.run

        def change_result(args, **options):
            result = run(args, **options)
            if "-verify" in args:
                self.assertEqual(result.returncode, 0)
                self.assertEqual(result.stderr, b"verify OK\n")
                result.stderr = b"verify failure\n"
            return result

        with patch.object(subprocess, "run", change_result), self.assertRaises(ValueError):
            self.check()

    def test_unrecognized_signed_fields_fail_closed(self):
        # Exercise policy separately from the signature. Editing the DER would
        # otherwise fail signature verification before the scope check ran.
        report = issuers._report(fixture("issuer-list"))
        key = "6C:F8:F2:54:3B:39:C3:20:76:48:A4:1D:6C:0C:D5:A7:39:1D:03:C8"
        self.assertEqual(issuers._metadata(report, ISSUED, "CN=issuer", key, ISSUED)["number"], 2)
        for original, replacement in (
            ("CRL Number", "Delta CRL Indicator"), ("CRL Number", "Unknown"),
            ("CRL Number", "Issuing Distribution Point"), ("CRL Number", "CRL Number: critical"),
            ("CRL extensions:", "CRL extensions:\nX509v3 CRL Number: 1"),
            ("Serial Number", "Certificate Issuer"), ("Next Update", "Missing"),
            ("Serial Number: 09", "Serial Number: -09"), ("CN=issuer", "CN=other"),
            ("ecdsa-with-SHA256", "ecdsa-with-SHA1"), (key, "00"),
            ("Jan  3", "Jan  1"), ("Jan  3", "Jan 32"), ("0x02", "-0x02"),
            ("0x02", "0x03"), ("Serial Number: 09", "Serial Number: " + "FF" * 20),
            ("Serial Number: 09", "Serial Number: 09\nCRL entry extensions:"),
            ("CRL extensions:", "CRL extensions:\nX509v3 Freshest CRL:"),
            ("0x02", "0x" + "FF" * 21),
        ):
            modified = report.replace(original, replacement)
            self.assertNotEqual(modified, report)
            with self.subTest(replacement=replacement), self.assertRaises(ValueError):
                issuers._metadata(modified, ISSUED, "CN=issuer", key, ISSUED)

    def test_command_invocation_is_isolated(self):
        run = subprocess.run
        calls = []

        def inspect(args, **options):
            calls.append(args)
            self.assertEqual(args[0], issuers._TOOL[0])
            self.assertEqual(options["env"], {"OPENSSL_CONF": "/dev/null", "LC_ALL": "C"})
            self.assertFalse(options.get("shell"))
            self.assertGreater(options["timeout"], 0)
            return run(args, **options)

        with patch.object(subprocess, "run", inspect):
            self.check()
        verify, = [args for args in calls if "-verify" in args]
        self.assertTrue({"-no-CAfile", "-no-CApath", "-no-CAstore"}.issubset(verify))
        self.assertRegex(verify[verify.index("-CAfile") + 1], r"^/dev/fd/\d+$")


if __name__ == "__main__":
    unittest.main()
