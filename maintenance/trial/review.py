"""Decisions for the fixed, non-browser certificate evidence bundle."""
from base64 import b64encode
from dataclasses import asdict, dataclass

from ct_evidence import AppleClaim, fingerprint, ordered, second, well_formed, within_window
from publishers import TARGETS, LIMIT, digest
from state import Refused, DAY

ISSUERS = ("rootca3", "e2m03")
SAVED = {*ISSUERS, "apple"}
PINS = set(TARGETS) - set(ISSUERS)


@dataclass(frozen=True)
class Policy:
    """A local review and references to the three required decisions."""

    pins: dict[str, str]
    claim: AppleClaim
    source: bytes
    provenance: str
    apple_reuse: str
    amazon_reuse: str


# Only a reviewed publisher-authenticated list and specific permitted
# reuse terms may supply pins. Never learn a pin from the first download.
APPROVED = None


def reviewed(policies):
    # Only the first review can stage a set. Allow at most one additional
    # review per retained snapshot so neither snapshot supplies its own pins.
    if type(policies) is not tuple or not policies or len(policies) > 3:
        raise Refused("unreviewed CT provenance or reuse terms")
    by_list = {}
    sources = set()
    for policy in policies:
        if type(policy) is not Policy or not well_formed(policy.claim):
            raise Refused("invalid CT review")
        decisions = (policy.provenance, policy.apple_reuse, policy.amazon_reuse)
        if any(type(ref) is not str or not ref.strip() for ref in decisions):
            raise Refused("missing provenance or reuse review")
        claim = policy.claim
        if (type(policy.pins) is not dict or set(policy.pins) != PINS
                or not all(fingerprint(value) for value in policy.pins.values())
                or policy.pins["apple"] != claim.list_sha256
                or type(policy.source) is not bytes or not 0 < len(policy.source) <= LIMIT
                or digest(policy.source) != claim.source_sha256):
            raise Refused("invalid publisher pins or source")
        if claim.list_sha256 in by_list or claim.source_sha256 in sources:
            raise Refused("ambiguous publication review")
        by_list[claim.list_sha256] = policy
        sources.add(claim.source_sha256)
    return by_list


def publication(item):
    try:
        claim = AppleClaim(**item["claim"])
        expected = item["pins"]["apple"]
    except (KeyError, TypeError) as error:
        raise Refused("missing or malformed CT claim") from error
    if not well_formed(claim) or claim.list_sha256 != expected:
        raise Refused("invalid CT claim")
    return claim


def dates(item, now):
    if not within_window(publication(item), now):
        raise Refused("invalid CT publication age")
    for role in ISSUERS:
        record = item[role]
        if (any(type(record[k]) is not int for k in ("issued", "expires", "number"))
                or record["number"] < 0 or not 0 <= now - record["issued"] < DAY
                or now >= record["expires"]):
            raise Refused("invalid CRL lifetime or number")


def verified_crl(role, raw, now, verify):
    try:
        record = verify(role, raw, now)
    except ValueError as error:
        raise Refused("CRL verification failed") from error
    if record["sha256"] != digest(raw):
        raise Refused("different CRL bytes")
    return {key: record[key] for key in ("number", "issued", "expires", "sha256")}


def evaluate(files, now, policies, verify):
    if (set(files) != set(TARGETS)
            or any(type(data) is not bytes or not 0 < len(data) <= LIMIT for data in files.values())):
        raise Refused("incomplete publisher set")
    reviewed(policies)
    current = policies[0]
    pins = {name: digest(files[name]) for name in PINS}
    if pins != current.pins:
        raise Refused("unreviewed publisher set")
    if not within_window(current.claim, now):
        raise Refused("invalid CT publication age")
    item = {"claim": asdict(current.claim), "pins": pins, "checked": now}
    for role in ISSUERS:
        item[role] = verified_crl(role, files[role], now, verify)
    dates(item, now)
    item["data"] = {key: b64encode(files[key]).decode("ascii") for key in SAVED}
    return item


def compare(old, new):
    # Same issue identifier with different content is ambiguous. No update
    # may move any issuer or CT watermark backwards, even after expiry.
    for role in ISSUERS:
        left, right = old[role], new[role]
        if (right["number"] < left["number"] or right["issued"] < left["issued"]
                or (right["number"] == left["number"] and left != right)):
            raise Refused("CRL rollback or conflicting revision")
    if (not second(old["checked"]) or not second(new["checked"])
            or new["checked"] < old["checked"] or not ordered(publication(old), publication(new))):
        raise Refused("CT rollback or conflicting revision")
