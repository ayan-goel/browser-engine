"""Decisions for the fixed, non-browser certificate evidence bundle."""
from base64 import b64encode
from dataclasses import asdict, dataclass

from ct_freshness import (Checked, Revision, fingerprint, follows, fresh, revision, second,
                          valid_revision, well_formed)
from publishers import AUTHORITIES, LIMIT, batch, digest, url
from state import Refused, DAY

PINS = {"apple", "schema", "apple_policy"}


def issuers(authority):
    """The root first, then the one issuer under it that signed the page."""
    if type(authority) is not str or authority not in AUTHORITIES:
        raise Refused("unapproved issuer")
    return ("rootca3", authority)


def held(item):
    return issuers(item.get("authority"))


def saved(authority):
    return {*issuers(authority), "apple"}


@dataclass(frozen=True)
class Policy:
    """One person's review of a set this tool fetched and then discarded.

    pins: SHA-256 of the list, schema and Apple's policy from the receipt.
    revision: both version numbers printed for that list.
    receipt: where the fetch receipt is recorded, with its UTC time.
    apple_reuse, amazon_reuse: where each publisher's permission is recorded.
    """

    pins: dict[str, str]
    revision: Revision
    receipt: str
    apple_reuse: str
    amazon_reuse: str


# INVARIANT: names only sets that were fetched and reviewed (ADR 258). The
# review never supplies a check time. Only a later fetch of the same bytes can
# do that, so this alone stages nothing and admits no page.
APPROVED = (Policy(
    pins={
        "apple": "db9e699ee69e1510640df2b6fb06d676b0be47ea12b30948676ab2436ade131a",
        "schema": "ec6bec17b6fe6b2088fd44fc078b09449da2be0a4b086202bf7d795e43483732",
        "apple_policy": "c39c8bfbc957a4b6d786bb26922d082c336155e5d3d8fb97f6c0bbcfcf97f31e",
    },
    revision=Revision(version=525, asset_version=33),
    receipt="BrowserEngineTrialReceipts/20261226T165243Z.txt on Ayan's Mac",
    apple_reuse="docs/first-load.md, Ayan's answer to Q4 on private copies",
    amazon_reuse="docs/first-load.md, Ayan's answer to Q4 on private copies",
),)


def key(pins):
    # The policy can change while the list does not, so the whole set of
    # pins identifies a review and one list may appear in more than one.
    return tuple(sorted(pins.items()))


def reviewed(policies):
    # Only the first review can stage a set. Allow at most one additional
    # review per retained snapshot so neither snapshot supplies its own pins.
    if type(policies) is not tuple or not policies or len(policies) > 3:
        raise Refused("unreviewed CT list or reuse terms")
    by_pins = {}
    lists = {}
    for policy in policies:
        if type(policy) is not Policy or not valid_revision(policy.revision):
            raise Refused("invalid CT review")
        decisions = (policy.receipt, policy.apple_reuse, policy.amazon_reuse)
        if any(type(ref) is not str or not ref.strip() for ref in decisions):
            raise Refused("missing fetch receipt or reuse review")
        if (type(policy.pins) is not dict or set(policy.pins) != PINS
                or not all(fingerprint(value) for value in policy.pins.values())):
            raise Refused("invalid publisher pins")
        # Two reviews must not give one version two lists.
        sha256 = policy.pins["apple"]
        if key(policy.pins) in by_pins or lists.setdefault(policy.revision.version, sha256) != sha256:
            raise Refused("ambiguous CT review")
        by_pins[key(policy.pins)] = policy
    return by_pins


def observation(item):
    try:
        checked = Checked(**item["ct"])
        expected = item["pins"]["apple"]
    except (KeyError, TypeError) as error:
        raise Refused("missing or malformed CT check") from error
    # A record from an earlier target is not evidence about the current one.
    if not well_formed(checked) or checked.sha256 != expected or checked.url != url("apple"):
        raise Refused("invalid CT check")
    return checked


def matches(checked, raw, policy):
    # Read the versions from the bytes each time. Neither the saved record
    # nor the review can restate them to avoid the rollback check.
    if digest(raw) != checked.sha256:
        raise Refused("changed CT list or version")
    if not policy.revision == revision(raw) == Revision(checked.version, checked.asset_version):
        raise Refused("changed CT list or version")


def dates(item, now):
    if not fresh(observation(item), now):
        raise Refused("CT list check expired or in the future")
    for role in held(item):
        record = item[role]
        if (any(type(record[k]) is not int for k in ("issued", "expires", "number", "fetched"))
                or record["number"] < 0 or not record["issued"] <= now < record["expires"]
                # ADR 258: the issuer's own expiry, and a copy we fetched within
                # the last day. A withdrawn list can then not linger here.
                or not 0 <= now - record["fetched"] < DAY):
            raise Refused("invalid CRL lifetime or number")


def verified_crl(role, raw, fetched, now, verify):
    try:
        record = verify(role, raw, now)
    except ValueError as error:
        raise Refused("CRL verification failed") from error
    if record["sha256"] != digest(raw):
        raise Refused("different CRL bytes")
    signed = {key: record[key] for key in ("number", "issued", "expires", "sha256")}
    return {**signed, "fetched": fetched}


def evaluate(files, fetched, authority, now, policies, verify):
    if (set(files) != set(batch(authority)) or set(fetched) != saved(authority)
            or any(type(data) is not bytes or not 0 < len(data) <= LIMIT for data in files.values())):
        raise Refused("incomplete publisher set")
    reviewed(policies)
    current = policies[0]
    pins = {name: digest(files[name]) for name in PINS}
    if pins != current.pins:
        raise Refused("unreviewed publisher set")
    checked = Checked(url("apple"), pins["apple"], current.revision.version,
                      current.revision.asset_version, fetched["apple"])
    matches(checked, files["apple"], current)
    item = {"ct": asdict(checked), "pins": pins, "checked": now, "authority": authority}
    if not fresh(observation(item), now):
        raise Refused("CT list check expired or in the future")
    for role in held(item):
        item[role] = verified_crl(role, files[role], fetched[role], now, verify)
    dates(item, now)
    item["data"] = {name: b64encode(files[name]).decode("ascii") for name in sorted(saved(authority))}
    return item


def compare(old, new):
    # Same issue identifier with different content is ambiguous. No update
    # may move any issuer or CT watermark backwards, even after expiry.
    # Another authority has numbers of its own. The root's still compare.
    for role in (role for role in held(new) if role in held(old)):
        left, right = old[role], new[role]
        same = all(left[k] == right[k] for k in ("number", "issued", "expires", "sha256"))
        if (right["number"] < left["number"] or right["issued"] < left["issued"]
                or right["fetched"] < old["checked"]
                or (right["number"] == left["number"] and not same)):
            raise Refused("CRL rollback or conflicting revision")
    if (not second(old["checked"]) or not second(new["checked"])
            or observation(new).fetched < old["checked"]
            or not follows(observation(old), observation(new))):
        raise Refused("CT rollback or conflicting revision")
