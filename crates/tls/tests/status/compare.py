"""Reproduce the ADR 303 exclusion table from a local Common CA Database V5 export."""

import csv
import hashlib
import io
from pathlib import Path
import sys


def exclusions(source):
    # A new report needs independent review before its decisions enter the build.
    if hashlib.sha256(source).hexdigest() != (
        "83bf517ac839f32de670229c3cd362788985c368f959bd90d8c51e0022953915"
    ):
        raise ValueError("Unreviewed CCADB V5 input")
    rows = csv.DictReader(io.StringIO(source.decode("utf-8"), newline=""))
    # Keep a denial even if a duplicate row carries an empty status.
    pins = {
        bytes.fromhex(row["SHA-256 Fingerprint"])
        for row in rows
        if row["Revocation Status"] in {"Revoked", "Parent Cert Revoked"}
    }
    if len(pins) != 3141 or any(len(pin) != 32 for pin in pins):
        raise ValueError("Unexpected exclusion set")
    # A matching count can hide a substitution. Reconstruct the prior
    # sorted snapshot with only the reviewed additions removed.
    additions = {bytes.fromhex(line) for line in
                 Path(__file__).with_name("december-28.sha256").read_text().splitlines()}
    original = b"".join(sorted(pins - additions))
    if len(additions) != 3 or not additions <= pins or hashlib.sha256(original).hexdigest() != (
        "84dc1968da34f60de79bd1c58283766f4bcc895ce938bf88dea9c3bfbaada7d4"
    ):
        raise ValueError("Exclusions differ from the reviewed additions")
    return b"".join(sorted(pins))


if __name__ == "__main__":
    expected = exclusions(Path(sys.argv[1]).read_bytes())
    compiled = Path(__file__).parents[2] / "src/certificate/status/ccadb.bin"
    if expected != compiled.read_bytes():
        raise SystemExit("Compiled certificate exclusions differ from CCADB")
    print("Matched all 3,141 certificate exclusions and preserved the previous 3,138.")
