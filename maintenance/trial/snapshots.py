"""Reconstruct trial evidence from the private record and independent local reviews."""

from base64 import b64decode, b64encode

from ct_evidence import second
from publishers import LIMIT, digest
from review import ISSUERS, SAVED, compare, dates, publication, reviewed, verified_crl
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
    if (set(item) != {"checked", "claim", "pins", "data", *ISSUERS}
            or not second(item["checked"]) or not second(when) or when < item["checked"]
            or type(item["data"]) is not dict or set(item["data"]) != SAVED):
        raise Refused("invalid snapshot")
    try:
        claim = publication(item)
        policy = policies[claim.list_sha256]
        if item["pins"] != policy.pins or claim != policy.claim:
            raise Refused("snapshot differs from local review")
        dates(item, when)
    except (KeyError, TypeError) as error:
        raise Refused("incomplete or unreviewed snapshot") from error

    files = {name: _decode(item["data"][name]) for name in SAVED}
    if digest(files["apple"]) != claim.list_sha256:
        raise Refused("changed CT list")
    for role in ISSUERS:
        if verified_crl(role, files[role], when, verify) != item[role]:
            raise Refused("changed CRL evidence")
    return files


def check_history(snapshots, policies, verify):
    # INVARIANT: an expired set may still veto a rollback. Rebuild it at
    # its original checked second without releasing its bytes for use.
    if type(snapshots) is not list or not 1 <= len(snapshots) <= 2:
        raise Refused("missing or invalid snapshot history")
    by_list = reviewed(policies)
    for item in snapshots:
        if type(item) is not dict:
            raise Refused("invalid snapshot")
        _recheck(item, item.get("checked"), by_list, verify)
    if len(snapshots) == 2:
        compare(snapshots[1], snapshots[0])


def restore(snapshots, clock, policies, verify):
    now = clock()
    if not second(now):
        raise Refused("invalid check time")
    check_history(snapshots, policies, verify)
    # Recheck current issuer validity at use. A previous review alone
    # cannot authorize fallback if the current list is absent or stale.
    current = policies[0]
    files = _recheck(snapshots[0], now, {current.claim.list_sha256: current}, verify)
    # Each issuer validation can run several external commands. A review
    # can expire while they run, just as it can during a refresh write.
    end = clock()
    if not second(end) or end < now:
        raise Refused("invalid or regressed return time")
    dates(snapshots[0], end)
    return files
