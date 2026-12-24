"""Age and ordering of the Apple CT list, counted from our own verified fetch."""

from dataclasses import dataclass
import json
import re

from state import DAY, Refused, unique

# Freshness limits how long we rely on a list without asking Apple again.
# It says nothing about when Apple last changed the list.
MAX_AGE = 7 * DAY


def second(value):
    # Keep the local model in nonnegative signed 64-bit Unix seconds.
    # Booleans and floats could otherwise compare equal to a valid time.
    return type(value) is int and 0 <= value < 2**63


def fingerprint(value):
    return type(value) is str and re.fullmatch("[0-9a-f]{64}", value) is not None


@dataclass(frozen=True)
class Revision:
    """Both version numbers inside one Apple list."""

    version: int
    asset_version: int


@dataclass(frozen=True)
class Checked:
    """One list as received. fetched is the second before the request began."""

    url: str
    sha256: str
    version: int
    asset_version: int
    fetched: int


def numbered(value):
    return type(value) is int and 0 < value < 2**63


def valid_revision(value):
    return type(value) is Revision and numbered(value.version) and numbered(value.asset_version)


def revision(raw):
    # Apple's published schema types version as text. Accept one canonical
    # decimal spelling so that no two spellings can name the same version.
    try:
        document = json.loads(raw, object_pairs_hook=unique)
    except (ValueError, RecursionError) as error:
        raise Refused("unreadable CT list") from error
    if type(document) is not dict:
        raise Refused("unexpected CT list")
    version = document.get("version")
    if type(version) is str and re.fullmatch("[1-9][0-9]{0,17}", version):
        version = int(version)
    found = Revision(version, document.get("assetVersion"))
    if not valid_revision(found):
        raise Refused("missing or unsupported CT list version")
    return found


def well_formed(checked):
    return (
        type(checked) is Checked
        and type(checked.url) is str
        and fingerprint(checked.sha256)
        and valid_revision(Revision(checked.version, checked.asset_version))
        and second(checked.fetched)
    )


def fresh(checked, now):
    # Expire at equality, matching the signed CRL cutoffs.
    return second(now) and 0 <= now - checked.fetched < MAX_AGE


def follows(old, new):
    # INVARIANT: a later fetch never lowers either version. The same list
    # version must be the same bytes, or one number would name two lists.
    return (
        new.fetched >= old.fetched
        and new.version >= old.version
        and new.asset_version >= old.asset_version
        and (new.version == old.version) == (new.sha256 == old.sha256)
    )
