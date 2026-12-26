"""Turn one staged, still valid set into the trial's compiled constant.

Step 9 of docs/trial-day.md. It makes no request and changes no source file.
It writes the publishers' bytes to one new private folder and prints the Rust
constant, which holds only digests, versions, times and the page.
"""
import os
from pathlib import Path
import pwd
import re
import sys
import time

# An isolated interpreter does not look beside the script for modules.
sys.path.insert(0, str(Path(__file__).resolve().parent))

from publishers import digest  # noqa: E402
from review import APPROVED, held  # noqa: E402
from snapshots import restore  # noqa: E402
from state import Refused, Store  # noqa: E402

FILES = {"apple": "apple.json", "rootca3": "rootca3.crl", "e2m01": "e2m01.crl", "e2m03": "e2m03.crl",
         "e2m04": "e2m04.crl"}
CERTIFICATES = {
    "rootca3": ("../../../../../tests/ct-reference/amazon-root-ca-3.der",
                "18ce6cfe7bf14e60b2e347b8dfe868cb31d02ebb3ada271569f50343b46db3a4"),
    "e2m01": ("../../../tests/issuers/e2m01.der",
              "332b101539fa89ca4e228719fe5287ab6869af31ab21cbf110f5dd3c5994c1c7"),
    "e2m03": ("../../../tests/chains/amazon/e2m03.cer",
              "493e78eee8cca1f26e6494ed924985af3fa9e6110eaa61c3214e8d73b4047316"),
    "e2m04": ("../../../tests/issuers/e2m04.der",
              "d241192cce57d438986723972dd6f18b5a3a3456a708e8f273d147223ab6fa5d"),
}


def split(page):
    """One exact spelling: a named HTTPS host and a plain path."""
    found = re.fullmatch(r"https://((?:[a-z0-9-]+\.)+[a-z][a-z0-9-]*)(/[A-Za-z0-9._~/-]*)", page)
    if not found or ".." in page:
        raise Refused("one exact page address is required")
    return found.groups()


def octets(name, indent, value, size=32):
    # Laid out as rustfmt does, so the pasted constant passes the source check.
    raw = value.to_bytes(size, "big") if type(value) is int else bytes.fromhex(value)
    rows = [", ".join(f"0x{byte:02x}" for byte in raw[start:start + 14]) for start in range(0, len(raw), 14)]
    pad = " " * indent
    return "\n".join([f"{pad}{name}: [", *(f"{pad}    {row}," for row in rows), f"{pad}],"])


def evidence(name):
    return f'include_bytes!(concat!(env!("TRIAL_EVIDENCE_DIR"), "/{name}"))'


def render(page, snapshots):
    """The whole constant. ready.py renders it again and compares the text."""
    host, path = split(page)
    current, earlier = snapshots[0], snapshots[-1]
    logs = current["ct"]
    lines = [
        "pub(super) const REVIEWED: Option<Material> = Some(Material {",
        f'    host: "{host}",', f'    path: "{path}",', "    logs: Logs {",
        f"        bytes: {evidence(FILES['apple'])},", octets("sha256", 8, logs["sha256"]),
        f"        fetched: {logs['fetched']},", "        floor: Revision {",
        f"            version: {earlier['ct']['version']},",
        f"            asset_version: {earlier['ct']['asset_version']},", "        },", "    },",
        "    issuers: ["]
    for role in held(current):
        place, pin = CERTIFICATES[role]
        # A change of authority starts with no older number to hold on to.
        floor = earlier.get(role, current[role])["number"]
        lines += ["        Issuer {", f'            certificate: include_bytes!("{place}"),',
                  octets("certificate_sha256", 12, pin),
                  f"            list: {evidence(FILES[role])},",
                  octets("list_sha256", 12, current[role]["sha256"]),
                  f"            fetched: {current[role]['fetched']},",
                  octets("floor", 12, floor, 20), "        },"]
    return "\n".join(lines + ["    ],", "});", ""])


def agrees(receipt, files, fetched):
    """The receipt was written by the batch itself, before this command."""
    lines = receipt.splitlines()
    wanted = [f"{name} {len(raw)} {digest(raw)}" for name, raw in files.items()]
    wanted += [f"{name} fetched at {second}" for name, second in fetched.items()]
    wanted += ["Staged one verified offline snapshot", "exit 0"]
    if any(lines.count(line) != 1 for line in wanted):
        raise Refused("the receipt describes another batch")


def save(folder, files):
    # A new folder each time. Never reuse one that something else prepared.
    folder.mkdir(mode=0o700)
    for name, raw in files.items():
        fd = os.open(folder / FILES[name], os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW, 0o600)
        with os.fdopen(fd, "wb") as file:
            file.write(raw)


def prepare(state, page, receipt, folder, clock, policies, verify):
    split(page)
    if not state.snapshots:
        raise Refused("no staged set")
    # Repeats every check of the batch: both signatures, all dates, the
    # review and the history. Returned bytes are the only ones written.
    files = restore(state.snapshots, clock, policies, verify)
    current = state.snapshots[0]
    fetched = {"apple": current["ct"]["fetched"], **{role: current[role]["fetched"] for role in held(current)}}
    agrees(receipt, files, fetched)
    text = render(page, state.snapshots)
    save(folder, files)
    return text


def main():
    if sys.platform != "darwin" or len(sys.argv) != 3:
        raise SystemExit("Expected one page address and one receipt on the development Mac")
    from issuers import check_crl

    os.umask(0o077)
    library = Path(pwd.getpwuid(os.getuid()).pw_dir) / "Library"
    folder = library / "BrowserEngineTrialEvidence"
    if not folder.is_dir():
        raise SystemExit("No bundle. no batch has run")
    try:
        with Store(folder) as state:
            text = prepare(state, sys.argv[1], Path(sys.argv[2]).read_text(), library / "BrowserEngineTrialBundle",
                           lambda: int(time.time()), APPROVED, check_crl)
    except (OSError, ValueError, KeyError, TypeError) as error:
        reason = str(error) if isinstance(error, Refused) else type(error).__name__
        raise SystemExit("No bundle. " + reason) from None
    print(text, end="")


if __name__ == "__main__":
    main()
