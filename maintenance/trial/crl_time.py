"""Signed CRL dates for the manual maintenance receipt, independent of list scope."""
from datetime import datetime, timezone
import re


class SignedRefusal(ValueError):
    """Expose only a fixed outcome and the issuer-signed update seconds."""

    def __init__(self, category, issued, expires):
        self.category = category
        self.issued = issued
        self.expires = expires
        super().__init__(f"signed dates {issued}..{expires}, refused ({category})")


def _second(text):
    if not re.fullmatch(r"[0-9]{4}-[0-9]{2}-[0-9]{2} [0-9]{2}:[0-9]{2}:[0-9]{2}Z", text):
        raise ValueError("unsupported date format")
    instant = datetime.strptime(text, "%Y-%m-%d %H:%M:%SZ")
    return int(instant.replace(tzinfo=timezone.utc).timestamp())


def checked_dates(report, subject, start, now):
    # Use a small fixed-field report after signature verification. An
    # unsupported entry extension must not obscure an expired issuer list.
    lines = report.decode("ascii").splitlines()
    if (len(lines) != 3 or lines[0] != "issuer=" + subject
            or not lines[1].startswith("lastUpdate=") or not lines[2].startswith("nextUpdate=")):
        raise ValueError("unrecognized issuer or dates")
    issued = _second(lines[1].removeprefix("lastUpdate="))
    expires = _second(lines[2].removeprefix("nextUpdate="))
    if issued < start or expires <= issued:
        raise SignedRefusal("interval", issued, expires)
    if issued > now:
        raise SignedRefusal("future", issued, expires)
    if expires <= now:
        raise SignedRefusal("expired", issued, expires)
    if now - issued >= 86400:
        raise SignedRefusal("age", issued, expires)
    return issued, expires
