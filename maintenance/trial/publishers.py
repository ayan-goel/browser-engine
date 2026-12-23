"""Fixed publisher requests. No URI, credentials or redirects from the caller."""
import hashlib
import http.client
import ssl
from types import MappingProxyType

from state import Refused

LIMIT = 4 << 20
# The historical path supplies the issuer names. Keep the fetch targets
# independent of downloaded certificates, HTML and response headers.
TARGETS = MappingProxyType({
    "rootca3": ("crl.rootca3.amazontrust.com", "/rootca3.crl"),
    "e2m03": ("crl.e2m03.amazontrust.com", "/e2m03.crl"),
    "apple": ("valid.apple.com", "/ct/log_list/current_log_list.json"),
    "schema": ("valid.apple.com", "/ct/log_list/current_log_list_schema.json"),
    "amazon_policy": ("www.amazontrust.com", "/repository/"),
    "apple_policy": ("support.apple.com", "/en-us/103214"),
})


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def body(response):
    if response.status != 200:
        # Do not disclose Location, diagnostics or any response body.
        raise Refused(f"HTTP {response.status}")
    if response.getheader("Content-Encoding", "identity").lower() != "identity":
        raise Refused("encoded body")
    length = response.getheader("Content-Length")
    if length is not None and (not length.isascii() or not length.isdecimal()
                               or len(length) > 10 or not 0 < int(length) <= LIMIT
                               or response.getheader("Transfer-Encoding") is not None):
        raise Refused("ambiguous or oversized response")
    raw = response.read(LIMIT + 1)
    if not 0 < len(raw) <= LIMIT or (length is not None and len(raw) != int(length)):
        raise Refused("incomplete or oversized response")
    return raw


def fetch(key):
    host, path = TARGETS[key]
    # In this standalone tool the explicit CA file avoids user trust stores
    # and environment-provided CA paths. No proxy, cookies or client identity.
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_CLIENT)
    context.load_verify_locations("/opt/homebrew/etc/openssl@3/cert.pem")
    context.hostname_checks_common_name = False
    connection = http.client.HTTPSConnection(host, timeout=10, context=context)
    try:
        connection.request("GET", path, headers={"Connection": "close"})
        with connection.getresponse() as response:
            return body(response)
    finally:
        connection.close()
