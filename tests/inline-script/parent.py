"""An additional Mac study with a signed direct parent and a constrained worker."""
import json
import os
from pathlib import Path
import plistlib
import re
import shutil
import subprocess
import sys

from channel import CheckError
from native import build_verifier, verify, worker_hash

OWNER = "local.browser-engine.inline-owner"
CASE = "pipeline::only_a_confined_child_can_receive_an_opening"


def select_owner(root, lines):
    # Cargo's artifact record distinguishes a test harness from a build
    # output with a similar name. Never select the newest file by time.
    candidates = []
    for line in lines:
        row = json.loads(line)
        if (row.get("reason") == "compiler-artifact" and row["target"]["name"] == "inline-page"
                and row["target"]["kind"] == ["bin"] and row["profile"]["test"] is True):
            candidates.append(row["executable"])
    if len(candidates) != 1 or not isinstance(candidates[0], str):
        raise CheckError("missing or ambiguous study owner")
    path = Path(candidates[0])
    if (path.parent != root / "target/release/deps" or path.resolve() != path
            or not re.fullmatch("inline_page-[0-9a-f]{16}", path.name)
            or not path.is_file() or not os.access(path, os.X_OK)):
        raise CheckError("unexpected study owner")
    return path


def check_constraint(banner, display, pin):
    # Verify the slot and the complete decoded dictionary. Reading back
    # the input plist cannot tell us which constraint the signature holds.
    labels = [line.strip() for line in banner.splitlines() if "Constraints" in line]
    if labels != ["Launch Constraints:", "Has Parent Launch Constraints"]:
        raise CheckError("unexpected parent constraint slot")
    if not re.fullmatch("[0-9a-f]{40}", pin):
        raise CheckError("invalid parent hash")
    prefix = [
        (1, "[Dict]"),
        (2, "[Key] ccat"), (2, "[Value]"), (3, "[Int] 0"),
        (2, "[Key] comp"), (2, "[Value]"), (3, "[Int] 1"),
        (2, "[Key] reqs"), (2, "[Value]"), (3, "[Dict]"),
    ]
    role = [(4, "[Key] signing-identifier"), (4, "[Value]"), (5, "[String] " + OWNER)]
    code = [(4, "[Key] cdhash"), (4, "[Value]"), (5, "[Data] " + pin)]
    suffix = [(2, "[Key] vers"), (2, "[Value]"), (3, "[Int] 1")]
    for facts in (role + code, code + role):
        if display.splitlines() == ["\t" * n + text for n, text in prefix + facts + suffix]:
            return
    # Preserve the diagnostic format for review on a new toolchain.
    # The rule is synthetic. Never include raw signer or hash values.
    shape = [re.sub(r"[A-Fa-f0-9]{2,}", "#", line.strip())[:96]
             for line in display.splitlines() if line.strip().startswith("[Data]")]
    raise CheckError(f"unrecognized embedded parent constraint {shape}")


def owner_pin(owner):
    subprocess.run(["codesign", "--verify", "--strict", owner], check=True)
    result = subprocess.run(["codesign", "-dvvv", owner], capture_output=True, text=True, check=True)
    fields = result.stderr.splitlines()
    if (f"Identifier={OWNER}" not in fields or "Signature=adhoc" not in fields
            or not any("flags=" in line and "runtime" in line for line in fields)):
        raise CheckError("owner signature")
    return worker_hash(fields)


def inspect(app, pin):
    _, digest = verify(app)
    report = subprocess.run(["codesign", "-d", "--verbose=4", app],
                            capture_output=True, text=True, check=True)
    check_constraint(report.stderr, report.stdout, pin)
    return digest


def signed_copy(root, executable):
    owner = root / "StudyOwner"
    shutil.copyfile(executable, owner)
    owner.chmod(0o700)
    signing = ["codesign", "--force", "--timestamp=none", "--sign", "-", "--options", "runtime"]
    subprocess.run([*signing, "-i", OWNER, owner], check=True)
    pin = owner_pin(owner)
    rule = root / "parent.plist"
    rule.write_bytes(plistlib.dumps({"signing-identifier": OWNER, "cdhash": bytes.fromhex(pin)}))
    subprocess.run(["codesign", "--validate-constraint", rule], check=True)

    # The private owner already expects these two fixed sibling paths.
    # Preserve the standalone copies and replace neither signed input in place.
    app = root / "InlineStudy.app"
    standalone = root / "Standalone.app"
    app.rename(standalone)
    (root / "IdentityCheck.app").rename(root / "StandaloneCheck.app")
    shutil.copytree(standalone, app)
    subprocess.run([*signing, "--entitlements", "crates/script/macos/Worker.entitlements",
                    "--enforce-constraint-validity", "--launch-constraint-parent", rule, app],
                   check=True)
    digest = inspect(app, pin)
    build_verifier(root, digest)
    # Only a positive controlled launch here. A missing test or a signal
    # cannot count as evidence of successful constrained delivery.
    run = subprocess.run([owner, "--exact", CASE, "--test-threads=1"], cwd="/", env={},
                         stdin=subprocess.DEVNULL, capture_output=True, timeout=60, text=True)
    if (run.returncode or run.stderr or run.stdout.splitlines().count(f"test {CASE} ... ok") != 1):
        raise CheckError("constrained owner did not complete its delivery checks")
    if owner_pin(owner) != pin or inspect(app, pin) != digest:
        raise CheckError("study image changed")
    print("Constrained script worker matched the parent role and exact owner hash")


def main():
    root = Path.cwd().resolve()
    if not (root / ".reserved-vm").is_file() or (root / ".git").exists():
        raise CheckError("private archived build required")
    owner = select_owner(root, (root / "test-build.jsonl").read_text().splitlines())
    if sys.platform == "darwin":
        signed_copy(root, owner)
    elif sys.platform == "linux":
        result = subprocess.check_output([owner, "--list"], cwd="/", env={}, timeout=10, text=True)
        if result.splitlines().count(f"{CASE}: test") != 1:
            raise CheckError("missing integrated owner case")
        print("Selected the archived Rust test owner and its integrated case")
    else:
        raise CheckError("unsupported study platform")


if __name__ == "__main__":
    main()
