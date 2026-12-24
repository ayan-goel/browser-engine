"""Generate the synthetic receipt vector once. Requires python3-cryptography.

The historical Amazon receipts are all ECDSA with empty extensions. This
vector adds an RSA log and a nonempty extension field. The library's own
precertificate encoder supplies an expectation independent of the Rust code.
Every private key exists only in this process.
"""
import base64
import hashlib
import struct
import sys
from datetime import datetime, timezone
from pathlib import Path

from cryptography import x509
from cryptography.hazmat.primitives import hashes, serialization
from cryptography.hazmat.primitives.asymmetric import ec, padding, rsa
from cryptography.x509.oid import ExtendedKeyUsageOID, NameOID, ObjectIdentifier

DER = serialization.Encoding.DER
SPKI = serialization.PublicFormat.SubjectPublicKeyInfo
RECEIPTS = ObjectIdentifier("1.3.6.1.4.1.11129.2.4.2")
# 2026-12-31 00:00:00.123 UTC. The fraction exercises millisecond handling.
ISSUED = 1_798_675_200_123


def vector(size, data):
    return len(data).to_bytes(size, "big") + data


def octets(data):
    assert 256 <= len(data) < 65536
    return b"\x04\x82" + vector(2, data)


def name(text):
    return x509.Name([x509.NameAttribute(NameOID.COMMON_NAME, text)])


def spki(key):
    return key.public_key().public_bytes(DER, SPKI)


def receipt(key, scheme, extensions, issuer, tbs):
    signed = b"\0\0" + struct.pack(">QH", ISSUED, 1)
    signed += hashlib.sha256(spki(issuer)).digest() + vector(3, tbs) + vector(2, extensions)
    if scheme == 3:
        signature = key.sign(signed, ec.ECDSA(hashes.SHA256()))
    else:
        signature = key.sign(signed, padding.PKCS1v15(), hashes.SHA256())
    body = b"\0" + hashlib.sha256(spki(key)).digest() + struct.pack(">Q", ISSUED)
    return body + vector(2, extensions) + bytes([4, scheme]) + vector(2, signature)


out = Path(sys.argv[1])
if (out / "leaf.der").exists():
    raise SystemExit("Refusing to replace the reviewed vector.")
issuer, subject = (ec.generate_private_key(ec.SECP256R1()) for _ in range(2))
start, end = datetime(2027, 1, 1), datetime(2027, 3, 31, 23, 59, 59)
root = (
    x509.CertificateBuilder(name("CT vector issuer"), name("CT vector issuer"),
                            issuer.public_key(), 7, start, end)
    .add_extension(x509.BasicConstraints(True, None), critical=True)
    .sign(issuer, hashes.SHA256())
)
plain = x509.CertificateBuilder(root.subject, name("fixture.test"), subject.public_key(), 5, start, end)
plain = plain.add_extension(x509.SubjectAlternativeName([x509.DNSName("fixture.test")]), critical=False)
usage = x509.ExtendedKeyUsage([ExtendedKeyUsageOID.SERVER_AUTH])
expected = plain.add_extension(usage, critical=False).sign(issuer, hashes.SHA256()).tbs_certificate_bytes

logs = {
    "VectorEcdsa": (ec.generate_private_key(ec.SECP256R1()), 3, bytes.fromhex("0000050000000009")),
    "VectorRsa": (rsa.generate_private_key(65537, 2048), 1, b""),
}
entries = b"".join(vector(2, receipt(*log, issuer, expected)) for log in logs.values())
# Put the list between two other extensions so removal must rejoin both sides.
embedded = x509.UnrecognizedExtension(RECEIPTS, octets(vector(2, entries)))
leaf = plain.add_extension(embedded, critical=False).add_extension(usage, critical=False)
leaf = leaf.sign(issuer, hashes.SHA256())
assert leaf.tbs_precertificate_bytes == expected
(out / "issuer.der").write_bytes(root.public_bytes(DER))
(out / "leaf.der").write_bytes(leaf.public_bytes(DER))
(out / "precert.der").write_bytes(expected)
config = f"enabled_logs = {', '.join(logs)}\n"
for label, (key, _, _) in logs.items():
    config += f"\n[{label}]\ndescription = {label}\nkey = {base64.b64encode(spki(key)).decode()}\n"
(out / "vector.cnf").write_text(config)
