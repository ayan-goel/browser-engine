"""Compare offline target inputs with ADR 105. This never builds or launches a child."""
from collections import defaultdict
from difflib import unified_diff
import json
from pathlib import Path
import plistlib
import subprocess
import tomllib

from sources import SourceError, verify_source

ROOT = Path(__file__).resolve().parents[2]
MAC = "aarch64-apple-darwin"
REGISTRY = "registry+https://github.com/rust-lang/crates.io-index"
WASMI = "73043945031ca07ab283bcad9d0d45c0c01cb4c7"
# The published ring archive reports a modified working tree. Treat the
# revision as a comparison point only, even if every digest agrees.
REVISIONS = {
    "ring": ("2723abbca9e83347d82b056d5b239c6604f786df", True),
    "rustls-webpki": ("7d4f8d83cc13d3f4169ef774aebb6319a376e000", False),
    "wasmi": (WASMI, False),
    "wasmi_ir": (WASMI, False),
    "wasmi_collections": (WASMI, False),
    "wasmi_core": (WASMI, False),
}


def cargo(command, *args):
    # Diagnostics may include local paths or unreviewed manifest content.
    try:
        return subprocess.check_output(
            ["cargo", command, "--locked", "--offline", *args],
            cwd=ROOT, text=True, stderr=subprocess.PIPE,
        )
    except (OSError, subprocess.CalledProcessError):
        raise SystemExit(f"Offline cargo {command} failed. Check the toolchain and cache.") from None


def tree(package, target, features, edges):
    # Resolve each root separately so feature unification with test peers or
    # another role cannot conceal a difference in the intended build.
    args = ["--features", features] if features else []
    rows = cargo("tree", "-p", package, "--target", target, "--edges", edges,
                 "--prefix", "none", "--no-dedupe", "--format", "{p}|{f}", *args)
    return set(rows.splitlines())


def inventory():
    packages = defaultdict(set)
    for root, target, features in [
        ("browser", MAC, ""),
        ("session", MAC, "protocol/page-abi"),
        ("broker", MAC, ""),
        ("isolator", MAC, "embedded"),
        ("render-module", "wasm32-unknown-unknown", ""),
        # The two script workers. No other role links a script engine.
        ("script", MAC, "reserved-vm"),
        ("page-script", MAC, "reserved-vm"),
    ]:
        normal = tree(root, target, features, "normal")
        for row in tree(root, target, features, "normal,build"):
            packages[row].add(root if row in normal else root + "-build")

    lock = tomllib.loads((ROOT / "Cargo.lock").read_text())["package"]
    checksums = {(p["name"], p["version"]): p["checksum"]
                 for p in lock if p.get("source") == REGISTRY}
    lines = []
    archives = {}
    for row, roles in sorted(packages.items()):
        identity, flags = row.split("|")
        name, version, *path = identity.split(" ", 2)
        version = version.removeprefix("v")
        key = (name, version)
        if path:
            if path != [f"({ROOT / 'crates' / name})"]:
                raise SystemExit(f"Unexpected package origin for {name}")
            source = "workspace"
        else:
            source = checksums[key]
            archives[key] = source
        lines.append(" ".join([name, version, flags or "-", ",".join(sorted(roles)), source]))
    return lines, archives


def verify_archives(archives):
    metadata = json.loads(cargo("metadata", "--format-version", "1", "--filter-platform", MAC))
    sources = {(p["name"], p["version"]): Path(p["manifest_path"]).parent
               for p in metadata["packages"] if p["source"] == REGISTRY}
    verified = {}
    for (name, version), digest in archives.items():
        source = sources[name, version]
        registry = source.parents[2]
        archive = registry / "cache" / source.parent.name / f"{name}-{version}.crate"
        try:
            verified[source] = verify_source(
                source, archive, f"{name}-{version}", digest, REVISIONS.get(name)
            )
        except SourceError as error:
            raise SystemExit(f"{name} {version} failed verification ({error}).") from None
    return verified


def verify_grants():
    # These are inputs to the offline composition. Only signed Mac evidence
    # can establish the effective grants on each of the five executables.
    host = ROOT / "crates/platform-macos"
    sandbox = "com.apple.security.app-sandbox"
    for path, expected in [
        ("Bundle/Browser.entitlements", {sandbox}),
        ("Renderer/Launcher/Raster.entitlements", {sandbox, "com.apple.security.inherit"}),
    ]:
        grants = plistlib.loads((host / path).read_bytes())
        if set(grants) != expected or any(value is not True for value in grants.values()):
            raise SystemExit(f"Unexpected entitlements in {path}")


def main():
    rows, archives = inventory()
    reviewed = Path(__file__).with_name("reviewed.txt").read_text().splitlines()
    if rows != reviewed:
        raise SystemExit("\n".join(unified_diff(reviewed, rows, "reviewed", "current", lineterm="")))
    verified = verify_archives(archives)
    verify_grants()
    count = sum(map(len, verified.values()))
    print(f"Matched seven target trees, {len(archives)} archives, {count} unpacked files "
          "and two entitlement inputs.")
    return verified


if __name__ == "__main__":
    main()
