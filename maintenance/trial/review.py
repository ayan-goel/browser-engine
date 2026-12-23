"""Decisions for the fixed, non-browser certificate evidence bundle."""
from base64 import b64decode, b64encode
from dataclasses import dataclass

from publishers import TARGETS, LIMIT, digest
from state import Refused, DAY

ISSUERS = ("rootca3", "e2m03")
SAVED = {*ISSUERS, "apple"}


@dataclass(frozen=True)
class Policy:
    pins: dict[str, str]
    published: int


# Only a reviewed publisher-authenticated list and specific permitted
# reuse terms may supply pins. Never learn a pin from the first download.
APPROVED = None


def dates(item, now):
    published = item["published"]
    if type(published) is not int or not 0 <= now - published <= 7 * DAY:
        raise Refused("invalid CT publication age")
    for role in ISSUERS:
        record = item[role]
        if (any(type(record[k]) is not int for k in ("issued", "expires", "number"))
                or record["number"] < 0 or not 0 <= now - record["issued"] < DAY
                or now >= record["expires"]):
            raise Refused("invalid CRL lifetime or number")


def evaluate(files, now, policy, verify):
    if set(files) != set(TARGETS) or any(not 0 < len(data) <= LIMIT for data in files.values()):
        raise Refused("incomplete publisher set")
    pins = {name: digest(raw) for name, raw in files.items() if name not in ISSUERS}
    if policy is None or pins != policy.pins:
        raise Refused("unreviewed CT provenance or reuse terms")
    item = {"published": policy.published, "pins": pins, "checked": now}
    for role in ISSUERS:
        record = verify(role, files[role], now)
        if record["sha256"] != digest(files[role]):
            raise Refused("different CRL bytes")
        item[role] = {key: record[key] for key in ("number", "issued", "expires", "sha256")}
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
    if (new["published"] < old["published"] or new["checked"] < old["checked"]
            or (new["published"] == old["published"]
                and old["pins"]["apple"] != new["pins"]["apple"])):
        raise Refused("CT rollback or conflicting revision")


def restore(item, now):
    if type(item["checked"]) is not int or now < item["checked"] or set(item["data"]) != SAVED:
        raise Refused("invalid snapshot")
    dates(item, now)
    result = {}
    for key in SAVED:
        data = b64decode(item["data"][key], validate=True)
        expected = item["pins"]["apple"] if key == "apple" else item[key]["sha256"]
        if not 0 < len(data) <= LIMIT or digest(data) != expected:
            raise Refused("changed local bytes")
        result[key] = data
    return result
