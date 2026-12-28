"""Manual pre-trial maintenance only. No scheduler or browser interface."""
import http.client
from html.parser import HTMLParser
import json
import os
from pathlib import Path
import pwd
import re
import signal
import sys
import time

from crl_time import SignedRefusal
from scope import check_leaf
from publishers import AUTHORITIES, batch, digest, fetch
from review import APPROVED, compare, dates, evaluate, issuers, saved
from snapshots import check_history
from state import KEPT, Refused, Store, unique


class PublicText(HTMLParser):
    def __init__(self):
        super().__init__()
        self.ignored = 0
        self.parts = []

    def handle_starttag(self, tag, attrs):
        if tag in {"script", "style", "template"}:
            self.ignored += 1

    def handle_endtag(self, tag):
        if tag in {"script", "style", "template"} and self.ignored:
            self.ignored -= 1

    def handle_data(self, data):
        # A manual reviewer can read limited policy notices, never input
        # links or arbitrary markup. No excerpt can grant reuse permission.
        if not self.ignored:
            # Apple's policy is Markdown, which arrives as one run of text.
            for line in data.splitlines():
                excerpt = " ".join(line.split())
                if len(self.parts) < 10 and re.search(
                        r"licen[sc]e|reuse|reproduction|redistribut|copyright|terms of use|permission",
                        excerpt, re.I):
                    self.parts.append(ascii(excerpt[:220]))


def visible(name):
    # Report the exact schema key but never its address or arbitrary
    # punctuation in a publisher-controlled field name.
    return name == "$schema" or re.fullmatch(r"[A-Za-z0-9_]{1,40}", name) is not None


def describe(key, data):
    # Report only bounded public metadata. The schema and policy are also kept,
    # as inert bytes for review. Never save another unreviewed response
    # or accept operator names, links or publisher text as instructions.
    print(key, len(data), digest(data))
    if key in {"apple", "schema"}:
        document = json.loads(data, object_pairs_hook=unique)
        if not isinstance(document, dict):
            raise Refused("unexpected publisher document")
        print(key, "fields", sorted(k for k in document if visible(k))[:24])
        for name in ("version", "log_list_timestamp", "timestamp", "assetVersion", "assetVersionV2"):
            value = str(document.get(name, ""))
            if re.fullmatch(r"[0-9.TZ:+-]{1,40}", value):
                print(key, name, value)
    if key == "apple":
        # Keep the receipt bounded. Only the reader can accept a document.
        print(key, "layout", *layout(document))
    if key.endswith("_policy"):
        notices = PublicText()
        notices.feed(data.decode("utf-8", "replace"))
        notices.close()
        print(key, "policy notices", notices.parts)


def layout(document):
    """Field names by place and the spelling of dates, never any value."""
    names, dates = set(), set()

    def walk(value, place):
        for name, inner in value.items() if isinstance(value, dict) else ():
            if visible(name):
                names.add(f"{place}{name}")
                walk(inner, f"{place}{name}.")
        for inner in value if isinstance(value, list) else ():
            walk(inner, place)
        if isinstance(value, str) and re.fullmatch(r"[0-9]{4}-[0-9TZ:.+-]{4,30}", value):
            dates.add(re.sub("[0-9]", "9", value))

    walk(document, "")
    return sorted(names)[:80], sorted(dates)[:8]


def reason(error):
    # Preserve a useful refusal category without reflecting downloaded
    # values, tool diagnostics or local file names in a shared report.
    if isinstance(error, (Refused, SignedRefusal)):
        return str(error)
    if type(error) is ValueError:
        for category in ("CRL outside freshness window", "unsupported CRL header",
                         "unsupported CRL scope or number", "unsupported revocation entries",
                         "invalid CRL issuer", "expected exactly one DER CRL",
                         "OpenSSL refused the input or returned unexpected diagnostics"):
            if str(error) == category:
                return category
    return type(error).__name__


def refresh(folder, authority, get, verify, clock, *, retry_leaf=None):
    # Refuse an unapproved issuer before the day is charged.
    sources, signers, dated = batch(authority), issuers(authority), saved(authority)
    with Store(folder) as state:
        if state.snapshots:
            check_history(state.snapshots, APPROVED, verify)
        if retry_leaf is None:
            state.reserve(clock())
        else:
            # INVARIANT: no general force switch. Only a fresh certificate
            # from the reviewed M01 preflight can use this one reservation.
            if authority != "e2m01":
                raise Refused("unexpected retry issuer")
            check_leaf(retry_leaf)
            state.reserve_m01_retry(clock())
        files, fetched = {}, {}
        for key in sources:
            try:
                # Date each list from before its request. Time spent waiting
                # can then only shorten its use, never extend it.
                started = clock()
                raw = get(key)
                describe(key, raw)
                if key in signers:
                    record = verify(key, raw, clock())
                    if record.get("requires_leaf") and retry_leaf is None:
                        raise Refused("missing scoped leaf preflight")
                    print(key, "signature and dates accepted", record["issued"], record["expires"])
                if key in KEPT:
                    # Before any verdict, so a refused batch can be reviewed.
                    state.keep(key, raw)
                    print(key, "kept for review")
                if key in dated:
                    fetched[key] = started
                    print(key, "fetched at", started)
                files[key] = raw
            except (Refused, OSError, ValueError, http.client.HTTPException) as error:
                print(key, reason(error))
        # Recheck the complete set at a single commit instant. Never publish
        # partial results or revive a prior snapshot after an error.
        now = clock()
        if now < state.last or any(not state.last <= start <= now for start in fetched.values()):
            raise Refused("clock rollback")
        candidate = evaluate(files, fetched, authority, now, APPROVED, verify)
        if state.snapshots:
            compare(state.snapshots[0], candidate)

        def recheck():
            end = clock()
            if end < now:
                raise Refused("clock rollback")
            dates(candidate, end)

        state.replace(candidate, recheck)


def main():
    retry = sys.argv[1:] == ["--retry-m01", "e2m01"]
    ordinary = len(sys.argv) == 3 and sys.argv[1] == "--before-offline-trial" and sys.argv[2] in AUTHORITIES
    if sys.platform != "darwin" or not (retry or ordinary):
        raise SystemExit("Expected a manual pre-trial run on the development Mac for one approved issuer")
    from issuers import check_crl

    home = Path(pwd.getpwuid(os.getuid()).pw_dir)
    parent = home / "Library"
    if parent.resolve(strict=True) != parent or parent.stat().st_uid != os.getuid():
        raise SystemExit("Expected a local owner directory")
    os.umask(0o077)
    # Bound the whole attempt even if name resolution or a slow response
    # consumes more than a socket timeout. An interruption costs the day.
    signal.alarm(120)
    try:
        leaf = sys.stdin.buffer.read(65536) if retry else None
        refresh(parent / "BrowserEngineTrialEvidence", sys.argv[2], fetch, check_crl,
                lambda: int(time.time()), retry_leaf=leaf)
    except (OSError, ValueError, KeyError, TypeError, RecursionError) as error:
        reason = str(error) if isinstance(error, Refused) else type(error).__name__
        raise SystemExit("No new snapshot accepted. " + reason) from None
    finally:
        signal.alarm(0)
    print("Staged one verified offline snapshot")


if __name__ == "__main__":
    main()
