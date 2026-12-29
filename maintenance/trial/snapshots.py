"""Reconstruct trial evidence from the private record and independent local reviews."""

from base64 import b64decode, b64encode

from ct_freshness import second
from publishers import LIMIT
from review import compare, dates, held, key, matches, observation, reviewed, saved, verified_crl
from state import Refused


def _decode(text):
    # Reject oversized and alternate encodings before passing any bytes to
    # the issuer tool. Each body has its own limit inside the record cap.
    if type(text) is not str or len(text) > 4 * ((LIMIT + 2) // 3):
        raise Refused("invalid snapshot body")
    try:
        raw = b64decode(text, validate=True)
    except ValueError as error:
        raise Refused("invalid snapshot encoding") from error
    if not 0 < len(raw) <= LIMIT or b64encode(raw).decode("ascii") != text:
        raise Refused("invalid snapshot body")
    return raw


def _recheck(item, when, policies, verify):
    roles = held(item)
    names = saved(item["authority"])
    if (set(item) != {"authority", "checked", "ct", "pins", "data", *roles}
            or not second(item["checked"]) or not second(when) or when < item["checked"]
            or type(item["data"]) is not dict or set(item["data"]) != names):
        raise Refused("invalid snapshot")
    try:
        checked = observation(item)
        policy = policies[key(item["pins"])]
        if max(checked.fetched, *(item[role]["fetched"] for role in roles)) > item["checked"]:
            raise Refused("a fetch later than its snapshot")
        dates(item, when)
    except (AttributeError, KeyError, TypeError) as error:
        raise Refused("incomplete or unreviewed snapshot") from error

    files = {name: _decode(item["data"][name]) for name in sorted(names)}
    matches(checked, files["apple"], policy)
    for role in roles:
        if verified_crl(role, files[role], item[role]["fetched"], when, verify) != item[role]:
            raise Refused("changed CRL evidence")
    return files


def check_history(snapshots, policies, verify):
    # INVARIANT: an expired set may still veto a rollback. Rebuild it at
    # its original checked second without releasing its bytes for use.
    if type(snapshots) is not list or not 1 <= len(snapshots) <= 2:
        raise Refused("missing or invalid snapshot history")
    by_pins = reviewed(policies)
    for item in snapshots:
        if type(item) is not dict:
            raise Refused("invalid snapshot")
        _recheck(item, item.get("checked"), by_pins, verify)
    if len(snapshots) == 2:
        compare(snapshots[1], snapshots[0])


def verified_history(snapshots, clock, policies, verify):
    """Only for the signed installer's rollback floor. Never update dates."""
    now = clock()
    check_history(snapshots, policies, verify)
    first = snapshots[0]
    if not second(now) or now < first["checked"]:
        raise Refused("clock rollback")
    current = policies[0]
    files = _recheck(first, first["checked"], {key(current.pins): current}, verify)
    end = clock()
    if not second(end) or end < now:
        raise Refused("clock rollback")
    return files


def restore(snapshots, clock, policies, verify):
    now = clock()
    if not second(now):
        raise Refused("invalid check time")
    check_history(snapshots, policies, verify)
    # Recheck current issuer validity at use. A previous review alone
    # cannot authorize fallback if the current list is absent or stale.
    current = policies[0]
    files = _recheck(snapshots[0], now, {key(current.pins): current}, verify)
    # Each issuer validation can run several external commands. A review
    # can expire while they run, just as it can during a refresh write.
    end = clock()
    if not second(end) or end < now:
        raise Refused("invalid or regressed return time")
    dates(snapshots[0], end)
    return files
