"""Narrow RFC 5280 profile for the reviewed M01 leaf and its direct CRL."""
from hashlib import sha256

# This is the name signed into the certificate, never a fetch target.
URI = b"http://crl.e2m01.amazontrust.com/e2m01.crl"
LEAF = "a6808c1e93019272af1a19be025b266d6e432c7af4d53fa5fd33ce286d2ab4b0"
IDP = b"\x55\x1d\x1c"
POINTS = b"\x55\x1d\x1f"
BASIC = b"\x55\x1d\x13"
KEY = b"\x55\x1d\x23"
NUMBER = b"\x55\x1d\x14"


def short(tag, body):
    # Only fixed, reviewed names below 128 bytes use this encoder.
    if len(body) >= 128:
        raise ValueError("oversized scope constant")
    return bytes([tag, len(body)]) + body


NAME = short(0xa0, short(0xa0, short(0x86, URI)))
DIRECT = short(0x30, NAME)
USERS = short(0x30, NAME + b"\x81\x01\xff")
LEAF_POINT = short(0x30, DIRECT)


class Cursor:
    def __init__(self, data):
        self.data = memoryview(data)

    def take(self, *tags):
        data = self.data
        if len(data) < 2 or data[0] not in tags:
            raise ValueError("missing scope field")
        start, size = 2, data[1]
        if size >= 128:
            # The enclosing CRL is below 4 MiB. Refuse indefinite and
            # overlong lengths, including redundant leading zeroes.
            start += size - 128
            if not 3 <= start <= 5 or len(data) < start or not data[2]:
                raise ValueError("invalid scope length")
            size = int.from_bytes(data[2:start], "big")
            if size < 128:
                raise ValueError("nonminimal scope length")
        if start + size > len(data):
            raise ValueError("truncated scope field")
        self.data = data[start + size:]
        return data[start:start + size]

    def only(self, tag):
        value = self.take(tag)
        if self.data:
            raise ValueError("extra scope fields")
        return value


def extensions(raw, *, leaf):
    outer = Cursor(Cursor(raw).only(0x30))
    tbs = Cursor(outer.take(0x30))
    outer.take(0x30)
    outer.only(3)
    if leaf and tbs.take(0xa0) != b"\x02\x01\x02":
        raise ValueError("expected v3 leaf")
    tbs.take(2)
    tbs.take(0x30)
    tbs.take(0x30)
    if leaf:
        for _ in range(3):
            tbs.take(0x30)
    else:
        tbs.take(0x17, 0x18)
        tbs.take(0x17, 0x18)
        if tbs.data[:1] == b"\x30":
            tbs.take(0x30)
    entries = Cursor(Cursor(tbs.only(0xa3 if leaf else 0xa0)).only(0x30))
    found = {}
    while entries.data:
        extension = Cursor(entries.take(0x30))
        oid = bytes(extension.take(6))
        if oid in found or len(found) >= (64 if leaf else 3):
            raise ValueError("duplicate or excess extensions")
        critical = extension.data[:1] == b"\x01"
        if critical and extension.take(1) != b"\xff":
            raise ValueError("noncanonical criticality")
        found[oid] = critical, extension.only(4)
    return found


def check_leaf(raw):
    # The preflight already checked TLS, host and issuer. Bind the
    # exception to that same reviewed certificate before charging it.
    if not 0 < len(raw) <= 65535 or sha256(raw).hexdigest() != LEAF:
        raise ValueError("another preflight certificate")
    fields = extensions(raw, leaf=True)
    if (fields.get(POINTS) != (False, LEAF_POINT)
            or BASIC in fields and fields[BASIC][1] != b"\x30\x00"):
        raise ValueError("unsupported end entity scope")


def check_list(raw, role):
    fields = extensions(raw, leaf=False)
    if set(fields) - {IDP} != {KEY, NUMBER} or fields[KEY][0] or fields[NUMBER][0]:
        raise ValueError("unsupported CRL scope or number")
    if IDP not in fields:
        return None
    critical, value = fields[IDP]
    # INVARIANT: the exact encoding excludes every reason mask, relative
    # name, indirect issuer, CA-only or attribute-only list and extra field.
    if role != "e2m01" or not critical or value not in (DIRECT, USERS):
        raise ValueError("unsupported issuing distribution point")
    return value == USERS


def check_display(lines, users):
    if users is None:
        return lines
    # OpenSSL can print the optional flag beside the URI or below it.
    # Only reconcile the display after the signed DER matched exactly.
    first = lines.index("X509v3 Issuing Distribution Point: critical", 8)
    if first not in (8, 10, 12):
        raise ValueError("unexpected scope position")
    end = first + 1
    while end < len(lines) and end <= first + 5 and not lines[end].startswith(
            ("X509v3 ", "Revoked Certificates:", "No Revoked Certificates.")):
        end += 1
    expected = "Full Name: URI:" + URI.decode() + (" Only User Certificates" if users else "")
    if " ".join(" ".join(lines[first+1:end]).split()) != expected:
        raise ValueError("scope display disagreement")
    return lines[:first] + lines[end:]
