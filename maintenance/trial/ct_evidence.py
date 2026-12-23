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


def _second(value):
    # Keep the local model in nonnegative signed 64-bit Unix seconds.
    # Booleans and floats could otherwise compare equal to a valid endpoint.
    return type(value) is int and 0 <= value < 2**63


def _fingerprint(value):
    return type(value) is str and re.fullmatch("[0-9a-f]{64}", value) is not None


def _well_formed(claim):
    return (
        type(claim) is AppleClaim
        and _fingerprint(claim.list_sha256)
        and _fingerprint(claim.source_sha256)
        and claim.list_sha256 != claim.source_sha256
        and _second(claim.earliest)
        and _second(claim.latest)
        and claim.earliest <= claim.latest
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
    if not _second(now) or not _well_formed(claim):
        return Gap.INVALID_CLAIM
    if digest(list_bytes) != claim.list_sha256:
        return Gap.LIST_MISMATCH
    if digest(source_bytes) != claim.source_sha256:
        return Gap.SOURCE_MISMATCH

    # The earliest possible second bounds maximum age. Even the latest
    # possible second must already have happened, including on a recheck.
    if claim.earliest < now - 7 * DAY or claim.latest > now:
        return Gap.OUTSIDE_WINDOW
    if previous is not None:
        if not _well_formed(previous):
            return Gap.INVALID_CLAIM
        # Even after expiry, permit only an identical observation or a
        # strictly later revision with its own single-list statement.
        if previous != claim and (
            previous.list_sha256 == claim.list_sha256
            or previous.source_sha256 == claim.source_sha256
            or previous.latest >= claim.earliest
        ):
            return Gap.AMBIGUOUS_REVISION

    # INVARIANT: matching bytes cannot establish who made the statement,
    # what it covers or whether either publication bound is genuine.
    return Gap.UNAUTHENTICATED
