"""Copy the locked crates.io archives into the project's own Cargo home.

usage: crates.py Cargo.lock <existing registry> <new registry>
Nothing is downloaded and the existing cache is only read. An archive whose
digest differs from the lock stops the install.
"""
from hashlib import sha256
from pathlib import Path
import sys
import tomllib

SOURCE = "registry+https://github.com/rust-lang/crates.io-index"
# Cargo names the crates.io cache with this hash of its address.
INDEX = "index.crates.io-1949cf8c6b5b557f"


def index_path(name):
    if len(name) < 3:
        return f"{len(name)}/{name}"
    if len(name) == 3:
        return f"3/{name[0]}/{name}"
    return f"{name[:2]}/{name[2:4]}/{name}"


def copy(old, new, relative, digest=None):
    source, target = old / relative, new / relative
    if source.is_symlink() or not source.is_file():
        return False
    data = source.read_bytes()
    if digest and sha256(data).hexdigest() != digest:
        raise SystemExit(f"{source.name} differs from Cargo.lock.")
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(data)
    return True


def main(lock, old, new):
    packages = [p for p in tomllib.loads(lock.read_text())["package"] if p.get("source") == SOURCE]
    missing = []
    copy(old, new, f"index/{INDEX}/config.json")
    for package in packages:
        name, version = package["name"], package["version"]
        copy(old, new, f"index/{INDEX}/.cache/{index_path(name)}")
        if not copy(old, new, f"cache/{INDEX}/{name}-{version}.crate", package["checksum"]):
            missing.append(f"{name} {version}")
    print(f"Copied {len(packages) - len(missing)} of {len(packages)} locked crates.")
    if missing:
        # Some locked packages serve only other systems, so a gap is normal.
        print("Not in the old cache: " + ", ".join(missing))


if __name__ == "__main__":
    if len(sys.argv) != 4:
        raise SystemExit(__doc__)
    main(*map(Path, sys.argv[1:]))
