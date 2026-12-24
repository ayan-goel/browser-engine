"""Real TLS handshakes in memory. No sockets and no publisher certificates."""
from pathlib import Path
import ssl
import subprocess
import sys
import tempfile
import unittest

from publishers import TARGETS, verified_context
from state import Refused

HOST = TARGETS["apple"][0]
OPENSSL = "/usr/bin/openssl" if sys.platform == "linux" else "/opt/homebrew/opt/openssl@3/bin/openssl"


def shake(context, server, name):
    a, b = ssl.MemoryBIO(), ssl.MemoryBIO()
    client = context.wrap_bio(a, b, server_hostname=name)
    peer = server.wrap_bio(b, a, server_side=True)
    done = set()
    for _ in range(10):
        for side in (client, peer):
            try:
                side.do_handshake()
                done.add(side)
            except ssl.SSLWantReadError:
                pass
        if len(done) == 2:
            return client.version()
    raise AssertionError("unfinished handshake")


class Connection(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        work = tempfile.TemporaryDirectory()
        cls.addClassCleanup(work.cleanup)
        cls.folder = Path(work.name)
        cls.good = cls.server("good", HOST, f"DNS:{HOST}")
        cls.other = cls.server("other", HOST, "DNS:other.invalid")
        cls.unnamed = cls.server("unnamed", HOST, "email:none@example.invalid")

    @classmethod
    def server(cls, name, subject, alternative):
        cert, key = cls.folder / f"{name}.pem", cls.folder / f"{name}.key"
        subprocess.run([OPENSSL, "req", "-x509", "-newkey", "ec", "-pkeyopt",
                        "ec_paramgen_curve:prime256v1", "-nodes", "-days", "2", "-subj", f"/CN={subject}",
                        "-addext", f"subjectAltName={alternative}", "-keyout", key, "-out", cert],
                       check=True, capture_output=True, env={"PATH": "/usr/bin:/bin"})
        context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        context.load_cert_chain(cert, key)
        return cert.read_bytes(), context

    def test_trusted_chain_and_exact_name_complete(self):
        # Vendor bundles carry comments that are not ASCII.
        bundle = "# Főtanúsítvány\n".encode() + self.good[0]
        self.assertIn(shake(verified_context(bundle), self.good[1], HOST), ("TLSv1.2", "TLSv1.3"))

    def test_untrusted_chain_and_other_names_are_refused(self):
        for bundle, server in ((self.other[0], self.good[1]), (self.other[0], self.other[1]),
                               (self.unnamed[0], self.unnamed[1])):
            with self.assertRaises(ssl.SSLCertVerificationError):
                shake(verified_context(bundle), server, HOST)

    def test_no_roots_and_no_old_protocols(self):
        for bundle in (b"", b"# comment only"):
            with self.assertRaises(Refused):
                verified_context(bundle)
        context = verified_context(self.good[0])
        self.assertEqual(context.minimum_version, ssl.TLSVersion.TLSv1_2)
        self.assertEqual(len(context.get_ca_certs()), 1)
