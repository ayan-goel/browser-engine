"""Refuse a script engine below the floor of a known memory-safety advisory."""
from pathlib import Path
import re
import tomllib

# RUSTSEC-2026-0709. The vendored C code reports a different version, so the
# crate version and its digest decide. Raise this with each new advisory.
FLOOR = (0, 15, 0)
FAMILY = {"rquickjs", "rquickjs-core", "rquickjs-sys"}


def main():
    packages = tomllib.loads(Path("Cargo.lock").read_text())["package"]
    engines = [p for p in packages if "quickjs" in p["name"]]
    if sorted(p["name"] for p in engines) != sorted(FAMILY):
        raise SystemExit("Expected exactly one locked copy of each script engine crate.")
    for package in engines:
        if tuple(map(int, package["version"].split("."))) < FLOOR:
            raise SystemExit(f"{package['name']} {package['version']} is below RUSTSEC-2026-0709.")
        if package.get("source") != "registry+https://github.com/rust-lang/crates.io-index":
            raise SystemExit(f"{package['name']} does not come from crates.io.")
    # The patched build pins the same archives. Neither copy may lag behind.
    recipe = Path("crates/script/reserve/vm.py").read_text()
    pins = dict(re.findall(r'"(rquickjs-\w+)": "([0-9a-f]{64})"', recipe))
    locked = {p["name"]: p["checksum"] for p in engines if p["name"] != "rquickjs"}
    if pins != locked or f'VERSION = "{engines[0]["version"]}"' not in recipe:
        raise SystemExit("The reserved VM recipe and Cargo.lock name different engines.")
    [exact] = re.findall(r'^rquickjs = "=([0-9.]+)"$', Path("crates/script/Cargo.toml").read_text(), re.M)
    if any(p["version"] != exact for p in engines):
        raise SystemExit("The script crate and Cargo.lock name different engines.")


if __name__ == "__main__":
    main()
