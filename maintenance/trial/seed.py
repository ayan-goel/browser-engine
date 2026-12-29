"""Export only the existing authenticated startup data. Never contact a publisher."""
from datetime import datetime, timezone
import os
from pathlib import Path
import pwd
import sys
import time

sys.path.insert(0, str(Path(__file__).resolve().parent))

from bundle import agrees
from issuers import _PINS, check_crl
from publishers import ROOTS, digest, system_roots
from review import APPROVED, held
from snapshots import restore, verified_history
from state import Refused, Store


def field(data, width):
    return len(data).to_bytes(width, "big") + data


def encode(state, receipt, clock, policies, verify):
    # Only the current verified batch may bootstrap a browser. Rebuild
    # its history and signed dates without resetting any fetch timestamp.
    return pack(state, receipt, restore(state.snapshots, clock, policies, verify))


def installation(state, receipt, clock, policies, verify):
    # History is sufficient to build. The runtime independently checks the
    # real clock before every page and renews expired data before lookup.
    return pack(state, receipt, verified_history(state.snapshots, clock, policies, verify))


def pack(state, receipt, files):
    item = state.snapshots[0]
    roles = held(item)
    fetched = {"apple": item["ct"]["fetched"], **{role: item[role]["fetched"] for role in roles}}
    if not 0 < state.last <= min(fetched.values()):
        raise Refused("the latest refresh did not produce this data")
    agrees(receipt, files, fetched)
    result = [b"BET\x01", state.last.to_bytes(8, "big"), item["checked"].to_bytes(8, "big"),
              fetched["apple"].to_bytes(8, "big"), field(files["apple"], 3), len(roles).to_bytes(2, "big")]
    for role in roles:
        path, pin = _PINS[role]
        cert = path.read_bytes()
        if digest(cert) != pin:
            raise Refused("issuer certificate mismatch")
        record = item[role]
        result.extend([fetched[role].to_bytes(8, "big"), record["number"].to_bytes(20, "big"),
                       bytes.fromhex(pin), bytes.fromhex(record["sha256"]),
                       field(cert, 2), field(files[role], 3)])
    return b"".join(result)


def main():
    if len(sys.argv) != 3 or sys.platform != "darwin":
        raise SystemExit("Expected two private output files on macOS")
    os.umask(0o077)
    library = Path(pwd.getpwuid(os.getuid()).pw_dir) / "Library"
    folder = library / "BrowserEngineTrialEvidence"
    if not folder.is_dir():
        raise SystemExit("No saved security data")
    with Store(folder) as state:
        name = datetime.fromtimestamp(state.last, timezone.utc).strftime("%Y%m%dT%H%M%SZ.txt")
        receipt = library / "BrowserEngineTrialReceipts" / name
        raw = installation(state, receipt.read_text(), lambda: int(time.time()), APPROVED, check_crl)
    # The build creates a fresh private directory. Never follow a symlink
    # or overwrite the last successful input when a new import fails.
    # Seal a copy of the OS trust bundle so the network worker never
    # needs permission to open an arbitrary file outside its sandbox.
    roots = system_roots(ROOTS)
    with open(sys.argv[2], "xb") as output:
        output.write(roots)
    with open(sys.argv[1], "xb") as output:
        output.write(raw)


if __name__ == "__main__":
    main()
