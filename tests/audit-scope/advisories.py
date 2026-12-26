"""Compare the locked packages with a local RustSec checkout.

usage: python3 -I tests/audit-scope/advisories.py ADVISORY_DB [CARGO_LOCK]
Reads files only. Fetching the database is a separate, deliberate step. A
range that this reader does not understand counts as affected.
"""
import re
import sys
import tomllib
from pathlib import Path


def version(text):
    core, _, pre = text.partition("+")[0].partition("-")
    numbers = tuple(int(part) for part in (core.split(".") + ["0", "0"])[:3])
    # A release sorts after its own prereleases.
    return numbers, not pre, pre


def within(found, requirement):
    """Whether one version meets every comma-separated part."""
    for part in requirement.split(","):
        match = re.fullmatch(r"\s*(>=|<=|>|<|=|\^|~)?\s*(\d+(?:\.\d+){0,2}(?:-[\w.]+)?)\s*", part)
        if not match:
            return False
        sign, bound = match[1] or "^", version(match[2])
        major, minor, patch = bound[0]
        if sign in "^~":
            if sign == "~" or (major == 0 and minor > 0):
                top = (major, minor + 1, 0)
            else:
                top = (major + 1, 0, 0) if major else (0, 0, patch + 1)
            good = found >= bound and found[0] < top
        else:
            good = {">=": found >= bound, "<=": found <= bound, ">": found > bound,
                    "<": found < bound, "=": found == bound}[sign]
        if not good:
            return False
    return True


def advisory(text):
    block = re.search(r"^```toml\n(.*?)^```", text, re.S | re.M)
    if not block:
        raise ValueError("Advisory without its header")
    data = tomllib.loads(block[1])
    ranges = data.get("versions", {})
    return data["advisory"], ranges.get("patched", []) + ranges.get("unaffected", [])


def compare(lock, database):
    packages = [p for p in tomllib.loads(lock)["package"] if "source" in p]
    affected, passed = [], []
    for package in packages:
        for path in sorted((database / "crates" / package["name"]).glob("*.md")):
            entry, safe = advisory(path.read_text())
            if entry.get("withdrawn"):
                continue
            found = version(package["version"])
            row = f"{package['name']} {package['version']} {entry['id']} {entry.get('informational', '')}".rstrip()
            (passed if any(within(found, r) for r in safe) else affected).append(row)
    return len(packages), affected, passed


def main():
    if len(sys.argv) not in (2, 3):
        raise SystemExit(__doc__)
    database = Path(sys.argv[1])
    lock = Path(sys.argv[2] if len(sys.argv) == 3 else "Cargo.lock")
    # An empty or wrong folder must not read as a clean result.
    if sum(1 for _ in (database / "crates").glob("*/RUSTSEC-*.md")) < 500:
        raise SystemExit("This is not a complete advisory database")
    count, affected, passed = compare(lock.read_text(), database)
    for row in affected:
        print("AFFECTED", row)
    print(f"{count} packages, {len(passed)} advisories already fixed, {len(affected)} open")
    raise SystemExit(bool(affected))


if __name__ == "__main__":
    main()
