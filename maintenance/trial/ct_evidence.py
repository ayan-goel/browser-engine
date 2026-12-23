"""Offline consistency checks only. No source can authorize a snapshot here."""

from dataclasses import dataclass
from enum import Enum, auto
import re
from typing import Optional

from publishers import LIMIT, digest
from state import DAY


@dataclass(frozen=True)
class AppleClaim:
    """Local transcription for one Apple CT list, never a publisher format."""

    list_sha256: str
    source_sha256: str
    earliest: int
    latest: int


class Gap(Enum):
    INVALID_BYTES = auto()
    INVALID_CLAIM = auto()
    LIST_MISMATCH = auto()
    SOURCE_MISMATCH = auto()
    OUTSIDE_WINDOW = auto()
    AMBIGUOUS_REVISION = auto()
    UNAUTHENTICATED = auto()


def second(value):
    # Keep the local model in nonnegative signed 64-bit Unix seconds.
    # Booleans and floats could otherwise compare equal to a valid endpoint.
    return type(value) is int and 0 <= value < 2**63


def fingerprint(value):
    return type(value) is str and re.fullmatch("[0-9a-f]{64}", value) is not None


def well_formed(claim):
    return (
        type(claim) is AppleClaim
        and fingerprint(claim.list_sha256)
        and fingerprint(claim.source_sha256)
        and claim.list_sha256 != claim.source_sha256
        and second(claim.earliest)
        and second(claim.latest)
        and claim.earliest <= claim.latest
    )


def within_window(claim, now):
    # The earliest bound determines maximum age. Even the latest possible
    # publication must already have happened at this checked second.
    return second(now) and now - 7 * DAY <= claim.earliest and claim.latest <= now


def ordered(previous, claim):
    # Even after expiry, require an exact repeat or a strictly later
    # revision with its own single-list statement.
    return previous == claim or (
        previous.list_sha256 != claim.list_sha256
        and previous.source_sha256 != claim.source_sha256
        and previous.latest < claim.earliest
    )


def publication_gap(
    list_bytes: bytes,
    source_bytes: bytes,
    claim: AppleClaim,
    now: int,
    *,
    previous: Optional[AppleClaim] = None,
) -> Gap:
    """Identify a reason to refuse a hypothetical local review at one checked second."""
    # Bound both immutable bodies before hashing. Parsing either as metadata
    # would let unreviewed publisher fields select the publication clock.
    if any(type(raw) is not bytes or not 0 < len(raw) <= LIMIT for raw in (list_bytes, source_bytes)):
        return Gap.INVALID_BYTES
    if not second(now) or not well_formed(claim):
        return Gap.INVALID_CLAIM
    if digest(list_bytes) != claim.list_sha256:
        return Gap.LIST_MISMATCH
    if digest(source_bytes) != claim.source_sha256:
        return Gap.SOURCE_MISMATCH

    if not within_window(claim, now):
        return Gap.OUTSIDE_WINDOW
    if previous is not None:
        if not well_formed(previous):
            return Gap.INVALID_CLAIM
        if not ordered(previous, claim):
            return Gap.AMBIGUOUS_REVISION

    # INVARIANT: matching bytes cannot establish who made the statement,
    # what it covers or whether either publication bound is genuine.
    return Gap.UNAUTHENTICATED
