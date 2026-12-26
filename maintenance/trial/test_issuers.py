"""Replay pinned CRLs at their synthetic clock without selecting a browser path."""

import base64
import hashlib
import json
import re
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path
from unittest.mock import patch

if __package__:
    # The other modules import each other by plain name.
    sys.path.insert(0, str(Path(__file__).parent))
    from . import issuers
else:
    import issuers
from bundle import CERTIFICATES
from publishers import AUTHORITIES, TARGETS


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
        with patch.object(issuers, "_PINS", {"e2m04": self.pins[signer]}):
            data = fixture(name) if raw is None else raw
            return issuers.check_crl("e2m04", data, now)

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
        self.assertEqual(self.check(now=ISSUED + 2 * DAY - 1)["issued"], ISSUED)
        for name, offset in (("future", 0), ("issuer-list", -1), ("short", 60),
                             ("short", 61), ("issuer-list", 2 * DAY), ("root-list", 2 * DAY + 1)):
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
        self.assertEqual(set(issuers._PINS), {"rootca3", *AUTHORITIES})
        subjects = {f"e2m0{n}": f"CN=Amazon ECDSA 256 M0{n},O=Amazon,C=US" for n in (1, 3, 4)}
        for role, subject in {"rootca3": "CN=Amazon Root CA 3,O=Amazon,C=US", **subjects}.items():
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

    def openssl(self, *args):
        return subprocess.check_output([issuers._TOOL[0], *args], text=True, stderr=subprocess.STDOUT,
                                       env={"OPENSSL_CONF": "/dev/null", "LC_ALL": "C"})

    def test_pinned_authority_has_exactly_the_reviewed_fields(self):
        # ADRs 241 and 258 list these values. The digest already fixes the
        # bytes, so this proves that the reviewed description belongs to them.
        for role, serial, minute, key_id, spki in (
                ("e2m01", "0773126684D577C0FCF8D3A342BEA86F94FC8F", "22:31:46",
                 "4F:59:FC:BC:06:16:28:BF:A2:C8:DB:08:FB:CF:13:24:BA:69:42:5C",
                 "427dab55bc82df04137b8aca241f5753559a0adc2d04da6eb0cedfe5e1e38fd3"),
                ("e2m03", "077312703D7951FD4EB2D73CAB826AFBAA080D", "22:33:55",
                 "CB:23:C3:F3:02:73:6F:BA:C1:A4:AD:F8:71:C6:10:28:16:DF:EC:BF",
                 "11e6a7320dd8ab2e9a3762e10b6f300038470c1fdccd9f64e1171ea6fa06c118"),
                ("e2m04", "07731272B752AC8ADCCB0A3027F7DFEC18424A", "22:34:28",
                 "20:76:A0:E1:59:26:ED:45:B4:02:72:19:C2:4D:AE:77:37:B4:1B:49",
                 "f1d71264818e9242405d5ef5307da5b0526e1bc4f61a4900ab7a06c1d0b8b07a")):
            with self.subTest(role=role):
                self.fields(role, serial, minute, key_id, spki)

    def fields(self, role, serial, minute, key_id, spki):
        path = str(issuers._PINS[role][0])
        report = self.openssl(
            "x509", "-inform", "DER", "-in", path, "-noout", "-nameopt", "RFC2253", "-serial",
            "-subject", "-issuer", "-dates", "-ext",
            "basicConstraints,keyUsage,subjectKeyIdentifier,authorityKeyIdentifier,crlDistributionPoints")
        self.assertEqual([" ".join(line.split()) for line in report.splitlines() if line.strip()], [
            f"serial={serial}",
            f"subject=CN=Amazon ECDSA 256 {role[-3:].upper()},O=Amazon,C=US",
            "issuer=CN=Amazon Root CA 3,O=Amazon,C=US",
            f"notBefore=Aug 23 {minute} 2022 GMT", f"notAfter=Aug 23 {minute} 2030 GMT",
            "X509v3 Basic Constraints: critical", "CA:TRUE, pathlen:0",
            "X509v3 Key Usage: critical", "Digital Signature, Certificate Sign, CRL Sign",
            "X509v3 Subject Key Identifier:",
            key_id,
            "X509v3 Authority Key Identifier:",
            "AB:B6:DB:D7:06:9E:37:AC:30:86:07:91:70:C7:9C:C4:19:B1:78:C0",
            "X509v3 CRL Distribution Points:", "Full Name:",
            "URI:http://crl.rootca3.amazontrust.com/rootca3.crl"])
        key = self.openssl("x509", "-inform", "DER", "-in", path, "-noout", "-pubkey")
        raw = base64.b64decode("".join(key.splitlines()[1:-1]))
        self.assertEqual(hashlib.sha256(raw).hexdigest(), spki)

    def test_pinned_root_signed_each_pinned_authority(self):
        def verify(root, role):
            with tempfile.TemporaryDirectory() as temp:
                files = []
                for index, path in enumerate((root, issuers._PINS[role][0])):
                    files.append(str(Path(temp) / f"{index}.pem"))
                    self.openssl("x509", "-inform", "DER", "-in", str(path), "-out", files[-1])
                return self.openssl("verify", "-no-CApath", "-no-CAstore", "-attime", str(ISSUED),
                                    "-CAfile", *files)

        for role in AUTHORITIES:
            self.assertTrue(verify(issuers._PINS["rootca3"][0], role).endswith(": OK\n"))
            with self.assertRaises(subprocess.CalledProcessError):
                verify(self.pins["root"][0], role)

    def test_every_list_has_one_source_and_the_browser_agrees(self):
        names = ("rootca3", *AUTHORITIES)
        self.assertEqual({key: TARGETS[key] for key in issuers._PINS},
                         {name: (f"crl.{name}.amazontrust.com", f"/{name}.crl") for name in names})
        source = (BASE / "crates/tls/src/certificate/trial/material.rs").read_text()
        # Both copies keep the root first.
        pins = [issuers._PINS[name][1] for name in names]
        self.assertEqual(re.findall('"([0-9a-f]{64})"', source), pins)
        self.assertEqual([CERTIFICATES[name][1] for name in names], pins)
        for name in names:
            place = BASE / "crates/tls/src/certificate/trial" / CERTIFICATES[name][0]
            self.assertEqual(place.resolve(), issuers._PINS[name][0].resolve())

    def reasoned(self, reasons, extensions=""):
        # A fresh authority signs a list whose entries state why, as Amazon's do.
        with tempfile.TemporaryDirectory() as temp:
            folder = Path(temp)
            rows = [f"R\t301231000000Z\t251201000000Z{reason and ',' + reason}\t{index + 16:X}\tunknown\t/CN=leaf{index}"
                    for index, reason in enumerate(reasons)]
            (folder / "index").write_text("".join(row + "\n" for row in rows))
            (folder / "number").write_text("07\n")
            (folder / "config").write_text(
                "[ca]\ndefault_ca=own\n[own]\ndatabase=index\ncrlnumber=number\ndefault_md=sha256\ncrl_extensions=ext\n"
                f"[ext]\nauthorityKeyIdentifier=keyid\n{extensions}\n[idp]\nfullname=URI:http://a.test/l.crl\n"
                "[req]\ndistinguished_name=name\n[name]\n")
            tool = lambda *args: subprocess.run([issuers._TOOL[0], *args], cwd=folder, check=True, capture_output=True,
                                                env={"OPENSSL_CONF": str(folder / "config"), "LC_ALL": "C"})
            tool("ecparam", "-name", "prime256v1", "-genkey", "-noout", "-out", "key")
            tool("req", "-x509", "-new", "-key", "key", "-sha256", "-days", "3", "-subj", "/CN=list", "-out", "ca",
                 "-addext", "basicConstraints=critical,CA:TRUE", "-addext", "keyUsage=critical,keyCertSign,cRLSign")
            tool("ca", "-gencrl", "-config", "config", "-cert", "ca", "-keyfile", "key", "-crldays", "2", "-out", "list")
            tool("crl", "-in", "list", "-outform", "DER", "-out", "list.der")
            tool("x509", "-in", "ca", "-outform", "DER", "-out", "ca.der")
            pin = (folder / "ca.der", hashlib.sha256((folder / "ca.der").read_bytes()).hexdigest())
            with patch.object(issuers, "_PINS", {"e2m01": pin}):
                return issuers.check_crl("e2m01", (folder / "list.der").read_bytes(), int(time.time()) + 1)

    def test_entries_may_state_a_reason_but_never_a_hold(self):
        reasons = ["", "keyCompromise", "affiliationChanged", "superseded", "cessationOfOperation", "CACompromise"]
        self.assertEqual(self.reasoned(reasons)["number"], 7)
        self.assertEqual(self.reasoned([])["number"], 7)
        for bad in (["certificateHold"], ["superseded", "removeFromCRL"]):
            with self.subTest(bad=bad), self.assertRaisesRegex(ValueError, "profile .*Reason Code"):
                self.reasoned(bad)

    def test_a_partial_list_is_refused_with_its_layout(self):
        with self.assertRaisesRegex(ValueError, "Issuing Distribution Point critical"):
            self.reasoned(["superseded"], "issuingDistributionPoint=critical,@idp")

    def test_an_entry_with_anything_else_is_refused(self):
        good = ["Revoked Certificates:", "Serial Number: 0A", "Revocation Date: Jan  1 00:00:00 2026 GMT",
                "CRL entry extensions:", "X509v3 CRL Reason Code:", "Superseded"]
        issuers._entries(good, ISSUED)
        issuers._entries(good + ["Serial Number: 0B"] + good[2:], ISSUED)
        for bad in (good[:-1], good[:-2], good[:4] + ["X509v3 CRL Reason Code: critical", "Superseded"],
                    good[:4] + ["Invalidity Date:", "Jan  1 00:00:00 2026 GMT"], good + ["Superseded"],
                    good + good[3:], good + good[1:], good[:5] + ["Something New"], good[:1] + good[3:]):
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                issuers._entries(bad, ISSUED)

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
