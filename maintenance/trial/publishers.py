"""Fixed publisher requests. No URI, credentials or redirects from the caller."""
import hashlib
import http.client
import os
import re
import ssl
import stat
from types import MappingProxyType

from state import Refused

LIMIT = 4 << 20
# Every CRL address matches a pinned certificate and the approval in
# ADR 258, which also dropped Amazon's policy page.
# Keep the fetch targets independent of downloaded certificates,
# HTML and response headers.
# The policy uses GitHub's raw file because the page around it changes on
# every request and could never match a reviewed digest.
TARGETS = MappingProxyType({
    "rootca3": ("crl.rootca3.amazontrust.com", "/rootca3.crl"),
    "e2m01": ("crl.e2m01.amazontrust.com", "/e2m01.crl"),
    "e2m03": ("crl.e2m03.amazontrust.com", "/e2m03.crl"),
    "e2m04": ("crl.e2m04.amazontrust.com", "/e2m04.crl"),
    "apple": ("valid.apple.com", "/ct/log_list/current_log_list.json"),
    "schema": ("valid.apple.com", "/ct/log_list/current_log_list_schema.json"),
    "apple_policy": ("raw.githubusercontent.com",
                     "/apple/apple-root-program/main/ct/ct-policy.md"),
})
# Sister issuers under Amazon Root CA 3. Ayan approved M01 to M04. M02 has no
# pin because its certificate was never seen, so it stays refused.
AUTHORITIES = ("e2m01", "e2m03", "e2m04")


def batch(authority):
    """The five sources of one batch, for the one issuer the page uses now."""
    if authority not in AUTHORITIES:
        raise Refused("unapproved issuer")
    return tuple(key for key in TARGETS if key == authority or key not in AUTHORITIES)


# macOS ships this root bundle. HTTPS is the only authority for the CT list,
# so roots added by Homebrew, a keychain or local software must not count.
ROOTS = "/private/etc/ssl/cert.pem"


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def url(key):
    host, path = TARGETS[key]
    return f"https://{host}{path}"


def system_roots(path):
    # Check the opened file, not its name, so a swap cannot pass the test.
    fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW)
    with os.fdopen(fd, "rb") as file:
        meta = os.fstat(fd)
        if meta.st_uid != 0 or not stat.S_ISREG(meta.st_mode) or meta.st_mode & 0o022:
            raise Refused("root bundle is not system owned")
        roots = file.read(LIMIT + 1)
        if not 0 < len(roots) <= LIMIT or len(roots) != meta.st_size:
            raise Refused("incomplete or oversized root bundle")
        return roots


def verified_context(bundle):
    # Pass only certificate blocks because the bundle's comments need not
    # be ASCII. Requiring a chain and name here is the whole of the list's
    # authenticity, so state both instead of relying on defaults.
    blocks = re.findall(rb"-----BEGIN CERTIFICATE-----[^-]+-----END CERTIFICATE-----", bundle)
    if not blocks:
        raise Refused("empty root bundle")
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_CLIENT)
    context.load_verify_locations(cadata=b"\n".join(blocks).decode("ascii"))
    context.verify_mode = ssl.CERT_REQUIRED
    context.check_hostname = True
    context.hostname_checks_common_name = False
    context.minimum_version = ssl.TLSVersion.TLSv1_2
    return context


def body(response):
    if response.status != 200:
        # Do not disclose Location, diagnostics or any response body.
        raise Refused(f"HTTP {response.status}")
    if response.getheader("Content-Encoding", "identity").lower() != "identity":
        raise Refused("encoded body")
    length = response.getheader("Content-Length")
    coding = response.getheader("Transfer-Encoding")
    if length is not None and (not length.isascii() or not length.isdecimal()
                               or len(length) > 10 or not 0 < int(length) <= LIMIT
                               or coding is not None):
        raise Refused("ambiguous or oversized response")
    # Without either framing, a cut connection looks like a complete body.
    if length is None and (coding is None or coding.lower() != "chunked"):
        raise Refused("unframed response")
    raw = response.read(LIMIT + 1)
    if not 0 < len(raw) <= LIMIT or (length is not None and len(raw) != int(length)):
        raise Refused("incomplete or oversized response")
    return raw


def fetch(key):
    host, path = TARGETS[key]
    # HTTPSConnection ignores proxy variables and never follows redirects.
    # One connection and one GET, with no cookies, client identity or retry.
    context = verified_context(system_roots(ROOTS))
    connection = http.client.HTTPSConnection(host, 443, timeout=10, context=context)
    try:
        connection.request("GET", path, headers={"Connection": "close"})
        with connection.getresponse() as response:
            return body(response)
    finally:
        connection.close()
