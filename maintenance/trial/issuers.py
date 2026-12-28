"""Offline CRL staging only. Path and revocation decisions still require webpki."""

import hashlib
import os
import re
import subprocess
from datetime import datetime, timezone
from pathlib import Path

if __package__:
    from . import scope
    from .crl_time import SignedRefusal, checked_dates
else:
    import scope
    from crl_time import SignedRefusal, checked_dates


_BASE = Path(__file__).resolve().parents[2]
# ADR 258 approves the root's list and those of its sister issuers. The
# browser's compiled bundle repeats these digests, and a test compares them.
_PINS = {
    "rootca3": (
        _BASE / "tests/ct-reference/amazon-root-ca-3.der",
        "18ce6cfe7bf14e60b2e347b8dfe868cb31d02ebb3ada271569f50343b46db3a4",
    ),
    "e2m01": (
        _BASE / "crates/tls/tests/issuers/e2m01.der",
        "332b101539fa89ca4e228719fe5287ab6869af31ab21cbf110f5dd3c5994c1c7",
    ),
    "e2m03": (
        _BASE / "crates/tls/tests/chains/amazon/e2m03.cer",
        "493e78eee8cca1f26e6494ed924985af3fa9e6110eaa61c3214e8d73b4047316",
    ),
    "e2m04": (
        _BASE / "crates/tls/tests/issuers/e2m04.der",
        "d241192cce57d438986723972dd6f18b5a3a3456a708e8f273d147223ab6fa5d",
    ),
}
_TOOL = (
    "/opt/homebrew/opt/openssl@3/bin/openssl",
    b"OpenSSL 3.6.2 7 Apr 2026 (Library: OpenSSL 3.6.2 7 Apr 2026)\n",
)
_ALGORITHM = "Signature Algorithm: ecdsa-with-SHA256"
_MONTHS = "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec".split()


def _run(data, *args, fds=(), expected=b""):
    # No inherited configuration, search path, shell or default trust inputs.
    result = subprocess.run(
        [_TOOL[0], *args], input=data, capture_output=True, timeout=10,
        env={"OPENSSL_CONF": "/dev/null", "LC_ALL": "C"}, pass_fds=fds,
    )
    # Some versions exit successfully even on "verify failure".
    if result.returncode != 0 or result.stderr != expected:
        raise ValueError("OpenSSL refused the input or returned unexpected diagnostics")
    return result.stdout


def _date(line, prefix):
    # OpenSSL prints English GMT even when Python's locale differs.
    match = re.fullmatch(re.escape(prefix) + r"([A-Za-z]{3}) ( [1-9]|[0-9]{2}) "
                         r"(\d\d):(\d\d):(\d\d) (\d{4}) GMT", line)
    if not match:
        raise ValueError("missing or invalid UTC time")
    month = _MONTHS.index(match[1]) + 1
    day, hour, minute, second, year = map(int, match.groups()[1:])
    return int(datetime(year, month, day, hour, minute, second, tzinfo=timezone.utc).timestamp())


def _issuer(pin, now):
    path, digest = pin
    with path.open("rb") as source:
        der = source.read(4096)
    if len(der) == 4096 or hashlib.sha256(der).hexdigest() != digest:
        raise ValueError("issuer pin mismatch")
    info = _run(der, "x509", "-inform", "DER", "-noout", "-nameopt", "RFC2253",
                "-subject", "-dates", "-ext", "basicConstraints,keyUsage,subjectKeyIdentifier")
    lines = [line.strip() for line in info.decode("ascii").splitlines()]
    subject = lines[0].removeprefix("subject=")
    start, end = _date(lines[1], "notBefore="), _date(lines[2], "notAfter=")
    fields = dict(zip(lines[3::2], lines[4::2]))
    usage = fields["X509v3 Key Usage: critical"].split(", ")
    key = fields["X509v3 Subject Key Identifier:"]
    if (len(lines) != 9 or not subject or subject == lines[0] or not start <= now <= end
            or fields["X509v3 Basic Constraints: critical"].split(", ")[0] != "CA:TRUE"
            or not {"Certificate Sign", "CRL Sign"}.issubset(usage)
            or not re.fullmatch(r"(?:[0-9A-F]{2}:){19}[0-9A-F]{2}", key)):
        raise ValueError("invalid CRL issuer")
    return _run(der, "x509", "-inform", "DER", "-outform", "PEM"), subject, key, start


def _verify(raw, pem):
    # Supply only the checked certificate through an inherited pipe. Opening
    # the checkout again by name would allow substitution after the pin check.
    reader, writer = os.pipe()
    with os.fdopen(reader, "rb") as ca:
        with os.fdopen(writer, "wb", buffering=0) as output:
            os.set_blocking(writer, False)
            if output.write(pem) != len(pem):
                raise ValueError("issuer pipe overflow")
        verified = _run(raw, "crl", "-inform", "DER", "-outform", "DER", "-verify",
                        "-no-CAfile", "-no-CApath", "-no-CAstore", "-CAfile",
                        f"/dev/fd/{ca.fileno()}", fds=(reader,), expected=b"verify OK\n")
    # OpenSSL can consume just the first object or accept PEM despite -inform.
    if verified != raw:
        raise ValueError("expected exactly one DER CRL")


def _report(raw):
    return _run(raw, "crl", "-inform", "DER", "-nameopt", "RFC2253",
                "-text", "-noout", "-crlnumber").decode("ascii")


def _unsigned(value):
    # A nonnegative RFC 5280 integer must fit 20 octets including the sign bit.
    number = int(value, 16)
    if number.bit_length() > 159:
        raise ValueError("CRL integer exceeds 20 octets")
    return number


# Both the browser rules for public issuers and Amazon's lists give a reason
# with an entry. It explains a revocation and never softens one. Leave out the
# two that can undo an entry: a hold, and a removal that only a delta may carry.
_REASONS = {"Unspecified", "Key Compromise", "CA Compromise", "Affiliation Changed", "Superseded",
            "Cessation Of Operation", "Privilege Withdrawn", "AA Compromise"}


def _entries(lines, issued):
    if lines == ["No Revoked Certificates."]:
        return
    if len(lines) < 3 or lines[0] != "Revoked Certificates:":
        raise ValueError("unsupported revocation entries")
    rest = iter(lines[1:])
    seen, line = set(), next(rest)
    while line is not None:
        match = re.fullmatch(r"Serial Number: ([A-F0-9]{1,40})", line)
        if not match:
            raise ValueError("unsupported serial or entry extension")
        serial = _unsigned(match[1])
        if serial == 0 or serial in seen or _date(next(rest, ""), "Revocation Date: ") > issued:
            raise ValueError("invalid revocation entry")
        seen.add(serial)
        line = next(rest, None)
        if line == "CRL entry extensions:":
            # INVARIANT: exactly one noncritical reason. OpenSSL prints a
            # critical flag after the name, which then matches nothing here.
            if next(rest, "") != "X509v3 CRL Reason Code:" or next(rest, "") not in _REASONS:
                raise ValueError("unsupported serial or entry extension")
            line = next(rest, None)


def _shape(report):
    """Names and counts of the extensions in one verified list, for the receipt."""
    names = re.findall(r"^ *(X509v3 [A-Za-z ]{1,40}|[0-9.]{5,60}):( critical)? *$", report, re.M)
    counts = {}
    for name, critical in names:
        counts[name + critical] = counts.get(name + critical, 0) + 1
    return dict(sorted(counts.items())[:12])


def _metadata(report, now, subject, key, start, users=None):
    lines = scope.check_display([line.strip() for line in report.splitlines()], users)
    number = re.fullmatch(r"crlNumber=0x([0-9A-F]{1,40})", lines[0])
    if not number or lines[1:5] != [
        "Certificate Revocation List (CRL):", "Version 2 (0x1)", _ALGORITHM, "Issuer: " + subject,
    ]:
        raise ValueError("unsupported CRL header")
    number = _unsigned(number[1])
    issued = _date(lines[5], "Last Update: ")
    expires = _date(lines[6], "Next Update: ")
    # The age that counts is the time since our own fetch. ADR 258 trusts a
    # list until its signed expiry, and the review holds the fetch times.
    if not start <= issued <= now < expires:
        raise ValueError("CRL outside freshness window")

    # After matching any reviewed IDP, exactly these two noncritical
    # extensions must remain. No delta or other scope is supported.
    extensions = dict(zip(lines[8:12:2], lines[9:12:2]))
    if lines[7] != "CRL extensions:" or extensions != {
        "X509v3 Authority Key Identifier:": key, "X509v3 CRL Number:": str(number),
    }:
        raise ValueError("unsupported CRL scope or number")
    end = lines.index(_ALGORITHM, 12)
    _entries(lines[12:end], issued)
    if lines[end + 1] != "Signature Value:" or not re.fullmatch(
            r"(?:[0-9a-f]{2}:)+[0-9a-f]{2}", "".join(lines[end + 2:])):
        raise ValueError("unexpected signature format")
    return {"issued": issued, "expires": expires, "number": number}


def check_crl(role: str, raw: bytes, now: int) -> dict:
    """Return signed list metadata or raise ValueError. Never authorize a request."""
    # Bound the input before invoking any decoder. Use one supplied Unix
    # second for all comparisons, even across a slow signature check.
    if (type(role) is not str or role not in _PINS or type(now) is not int or now < 0
            or type(raw) is not bytes or not 0 < len(raw) < 4 * 1024 * 1024):
        raise ValueError("invalid CRL input")
    try:
        if _run(b"", "version") != _TOOL[1]:
            raise ValueError("unexpected OpenSSL version")
        pem, subject, key, start = _issuer(_PINS[role], now)
        _verify(raw, pem)
        # INVARIANT: never expose purported signed dates until OpenSSL has
        # verified these exact bytes under the pinned issuer.
        concise = _run(raw, "crl", "-inform", "DER", "-noout", "-nameopt", "RFC2253",
                       "-dateopt", "iso_8601", "-issuer", "-lastupdate", "-nextupdate")
        issued, expires = checked_dates(concise, subject, start, now)
        report = _report(raw)
        try:
            users = scope.check_list(raw, role)
            metadata = _metadata(report, now, subject, key, start, users)
            if users is not None:
                metadata["requires_leaf"] = True
        except (ValueError, LookupError, OverflowError) as error:
            # A refused list is discarded, so say now what it was made of.
            raise SignedRefusal(f"profile {_shape(report)}", issued, expires) from error
        if (metadata["issued"], metadata["expires"]) != (issued, expires):
            raise SignedRefusal("disagreement", issued, expires)
        return {**metadata, "sha256": hashlib.sha256(raw).hexdigest()}
    except (OSError, subprocess.SubprocessError, LookupError, OverflowError) as error:
        raise ValueError("unable to verify CRL") from error
