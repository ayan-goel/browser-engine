"""The lock on the one-page trial build (ADR 244). It opens nothing itself.

usage: TRIAL_PAGE=… TRIAL_COMMIT=… TRIAL_EVIDENCE_DIR=… ready.py [--opening]
Exit 0 only when one exact page is named, that clean commit holds a filled
bundle for this page and its private bytes match and remain current. The bundle is empty
today, so this fails. Passing it is no approval: Ayan's go comes later.
"""
import os
import time
from pathlib import Path
import re
import stat
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "maintenance/trial"))
from bundle import CERTIFICATES, FILES, render  # noqa: E402
from ct_freshness import MAX_AGE, revision, second  # noqa: E402
from issuers import check_crl  # noqa: E402
from publishers import LIMIT, digest, url  # noqa: E402
from review import APPROVED, dates, held, reviewed, verified_crl  # noqa: E402
from state import DAY, Refused  # noqa: E402

MATERIAL = "crates/tls/src/certificate/trial/material.rs"
EMPTY = "pub(super) const REVIEWED: Option<Material> = None;"


def filled(source, page):
    """The constant must be exactly what bundle.py prints for this page."""
    if source.count("const REVIEWED:") != 1 or "pub(super) const REVIEWED:" not in source:
        raise Refused("ambiguous evidence bundle")
    if EMPTY in source:
        raise Refused("the evidence bundle is empty")
    block = source[source.index("pub(super) const REVIEWED:"):]
    digests = [bytes(int(byte, 16) for byte in re.findall(r"0x([0-9a-f]{2})", row))
               for row in re.findall(r"(?:sha256|floor): \[([^\]]*)\]", block)]
    numbers = [int(value) for value in re.findall(r"(?:fetched|version): (\d+),", block)]
    if [len(row) for row in digests] != [32, 32, 32, 20, 32, 32, 20] or len(numbers) != 5:
        raise Refused("malformed evidence bundle")
    logs, _, root, root_floor, authority, leaf, leaf_floor = digests
    named = [role for role, (_, pin) in CERTIFICATES.items() if role != "rootca3" and pin == authority.hex()]
    if len(named) != 1:
        raise Refused("another issuer certificate")
    role = named[0]
    fetched, version, asset, root_fetched, leaf_fetched = numbers

    def issuer(sha256, floor, second):
        return {"sha256": sha256.hex(), "number": int.from_bytes(floor, "big"), "fetched": second}

    snapshot = {"authority": role, "ct": dict(sha256=logs.hex(), fetched=fetched, version=version, asset_version=asset),
                "rootca3": issuer(root, root_floor, root_fetched),
                role: issuer(leaf, leaf_floor, leaf_fetched)}
    # Rendering again covers every byte of the block, the page included.
    if render(page, [snapshot]) != block:
        raise Refused("the evidence bundle names another page or was edited")
    return snapshot


def private(folder, pins, root=ROOT):
    path = Path(folder)
    meta = os.lstat(path)
    if (not path.is_absolute() or path.resolve() != path or path.is_relative_to(root)
            or meta.st_mode != stat.S_IFDIR | 0o700 or meta.st_uid != os.getuid()):
        raise Refused("the evidence folder is not private")
    if set(os.listdir(path)) != {FILES[name] for name in pins}:
        raise Refused("unexpected files beside the evidence, or an opened trial")
    files = {}
    for name in pins:
        fd = os.open(path / FILES[name], os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
        with os.fdopen(fd, "rb") as opened:
            meta = os.fstat(fd)
            if meta.st_mode != stat.S_IFREG | 0o600 or meta.st_nlink != 1 or meta.st_uid != os.getuid():
                raise Refused("evidence that others can reach")
            # Bound the read even if a file grows after fstat. Pass these
            # exact verified bytes to the date checks without reopening it.
            raw = opened.read(LIMIT + 1)
            if not 0 < len(raw) <= LIMIT or digest(raw) != pins[name]:
                raise Refused("evidence that differs from the reviewed bundle")
            files[name] = raw
    return files


def committed(commit, root=ROOT):
    def git(*command):
        return subprocess.run(["git", *command], cwd=root, check=True, capture_output=True, text=True).stdout

    if not re.fullmatch("[0-9a-f]{40}", commit) or git("rev-parse", "HEAD").strip() != commit:
        raise Refused("another commit is checked out")
    if git("status", "--porcelain"):
        raise Refused("the checkout has changes")


def now():
    return int(time.time())


def lifetime(snapshot, files):
    start = now()
    if not second(start):
        raise Refused("invalid clock")
    reviewed(APPROVED)
    policy = APPROVED[0]
    logs = snapshot["ct"]
    current = revision(files["apple"])
    if (policy.pins["apple"] != logs["sha256"] or current != policy.revision
            or current.version < logs["version"] or current.asset_version < logs["asset_version"]):
        raise Refused("unreviewed CT list or rollback")
    item = {"authority": snapshot["authority"], "pins": policy.pins,
            "ct": dict(url=url("apple"), sha256=logs["sha256"], fetched=logs["fetched"],
                       version=current.version, asset_version=current.asset_version)}
    ends = [logs["fetched"] + MAX_AGE]
    for role in held(snapshot):
        source = snapshot[role]
        record = verified_crl(role, files[role], source["fetched"], start, check_crl)
        if record["number"] < source["number"]:
            raise Refused("CRL rollback")
        item[role] = record
        ends.extend((record["expires"], record["fetched"] + DAY))
    # A valid list may expire during the signature checks. Repeat the
    # same exclusive limits as staging before returning a remaining time.
    dates(item, start)
    end = now()
    if not second(end) or end < start:
        raise Refused("invalid or regressed clock")
    dates(item, end)
    return min(ends) - end


def opening_window(remaining):
    # Repeat the runbook's minimum after the person has answered. A long
    # wait at the terminal must never spend a nearly expired trial.
    if remaining < 15 * 60:
        raise Refused("less than 15 minutes remain")


def check(page, commit, folder, root=ROOT):
    snapshot = filled((root / MATERIAL).read_text(), page)
    for place, sha256 in CERTIFICATES.values():
        if digest(((root / MATERIAL).parent / place).resolve().read_bytes()) != sha256:
            raise Refused("another issuer certificate")
    committed(commit, root)
    pins = {"apple": snapshot["ct"]["sha256"]}
    pins.update({role: snapshot[role]["sha256"] for role in held(snapshot)})
    return lifetime(snapshot, private(folder, pins, root))


def main():
    try:
        page, commit, folder = (os.environ[name] for name in ("TRIAL_PAGE", "TRIAL_COMMIT", "TRIAL_EVIDENCE_DIR"))
        if sys.argv[1:] not in ([], ["--opening"]):
            raise Refused("unknown readiness option")
        remaining = check(page, commit, folder)
        if sys.argv[1:]:
            opening_window(remaining)
    except KeyError:
        raise SystemExit("Trial build refused. Name the page, commit and evidence folder.") from None
    except (Refused, OSError, subprocess.CalledProcessError) as error:
        reason = str(error) if isinstance(error, Refused) else type(error).__name__
        raise SystemExit("Trial build refused. " + reason) from None
    print(f"One page, one commit and matching evidence: {page}")


if __name__ == "__main__":
    main()
