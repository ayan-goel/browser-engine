"""Reproduce the ADR 103 exclusion table from a local Common CA Database V5 export."""

import csv
import hashlib
import io
from pathlib import Path
import sys


def exclusions(source):
    # A new report needs independent review before its decisions enter the build.
    if hashlib.sha256(source).hexdigest() != (
        "b567857059775966f6a70dc0db366fc9e0f1c520d75872a0785d3f755fc59af4"
    ):
        raise ValueError("Unreviewed CCADB V5 input")
    rows = csv.DictReader(io.StringIO(source.decode("utf-8"), newline=""))
    # Keep a denial even if a duplicate row carries an empty status.
    pins = {
        bytes.fromhex(row["SHA-256 Fingerprint"])
        for row in rows
        if row["Revocation Status"] in {"Revoked", "Parent Cert Revoked"}
    }
    if len(pins) != 3138 or any(len(pin) != 32 for pin in pins):
        raise ValueError("Unexpected exclusion set")
    return b"".join(sorted(pins))


if __name__ == "__main__":
    expected = exclusions(Path(sys.argv[1]).read_bytes())
    compiled = Path(__file__).parents[2] / "src/certificate/status/ccadb.bin"
    if expected != compiled.read_bytes():
        raise SystemExit("Compiled certificate exclusions differ from CCADB")
    print("Matched all 3,138 certificate exclusions.")
