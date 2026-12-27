"""Inspect an existing signed network build. No build, launch or network operation."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))
import inspect_bundle  # noqa: E402

sys.path.insert(0, str(HERE.parent / "composition"))
import artifacts  # noqa: E402


def same(before, after):
    if before != after:
        raise ValueError("signed inventory changed")


def require_identity(record, digest):
    if not re.fullmatch("[a-f0-9]{64}", digest) or record["code_directory_sha256"] != digest:
        raise ValueError("another signed application")


def capture(tree, *, trial=False):
    variant = "trial" if trial else "sockets-checks-signed"
    app = Path("target/live-path") / variant / "Browser.app"
    identifier = "local.browser-engine.livepath." + ("trial" if trial else "signed")
    # Reject links before invoking tools or reading a file. The inventory
    # observes only the built bundle and guest in the expected checkout.
    for name in [app, Path("target/renderer.wasm"), Path("Cargo.lock")]:
        if name.resolve() != name.absolute():
            raise ValueError("indirect input")
    for path in artifacts.binaries(network=True).values():
        binary = app / "Contents" / path
        if binary.resolve() != binary.absolute() or not binary.is_file():
            raise ValueError("indirect executable")
    artifacts.output("codesign", "--verify", "--deep", "--strict", app)
    digest = inspect_bundle.inspect(app, identifier, "sockets", trial)
    record = artifacts.observe(app, tree, network=True)
    record["code_directory_sha256"] = digest
    record["variant"] = variant
    same(tree, artifacts.source())
    return record


def main():
    # No general bundle selector. For the final build require the normal
    # private evidence and source lock and the full packaging digest.
    if len(sys.argv) != 3 or sys.argv[1] != "--trial":
        raise SystemExit(2)
    sys.path.insert(0, str(ROOT / "crates/platform-macos/LivePath"))
    import ready
    try:
        # The source lock and all relative target paths must describe
        # the same checkout, even when called from another directory.
        if Path.cwd() != ROOT:
            raise ValueError("another checkout")
        ready.check(os.environ["TRIAL_PAGE"], os.environ["TRIAL_COMMIT"],
                    os.environ["TRIAL_EVIDENCE_DIR"])
        record = capture(artifacts.source(), trial=True)
        require_identity(record, sys.argv[2])
    except (KeyError, ValueError, OSError, subprocess.SubprocessError, ready.Refused):
        raise SystemExit("Trial inventory refused.") from None
    print(json.dumps(record, sort_keys=True))


if __name__ == "__main__":
    main()
