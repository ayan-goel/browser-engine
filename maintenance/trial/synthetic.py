"""Test inputs only. The command has no review loader or publisher override."""

from ct_evidence import AppleClaim
from publishers import digest
from review import Policy


def policy(files, earliest, latest, source=b"synthetic statement"):
    pins = {key: digest(data) for key, data in files.items() if key not in ("rootca3", "e2m03")}
    claim = AppleClaim(pins["apple"], digest(source), earliest, latest)
    return Policy(pins, claim, source, "fixture provenance", "fixture Apple", "fixture Amazon")
