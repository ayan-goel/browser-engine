"""Additional local signing requirements for an isolated development fixture."""
from pathlib import Path
import plistlib
import re
import shutil
import subprocess
import tempfile

from metadata import PINS, check_constraint
from pins import change, check_pins, configurations

HOST = Path("crates/platform-macos")
SANDBOX = HOST / "Bundle/Browser.entitlements"
INHERIT = HOST / "Renderer/Launcher/Raster.entitlements"


def _invoke(*command):
    # Commands and diagnostics can include local signing information.
    # Keep them inside the build and return a fixed error to the runner.
    try:
        result = subprocess.run(command, capture_output=True, timeout=30, text=True)
    except (OSError, subprocess.TimeoutExpired):
        raise RuntimeError("Local signing tool unavailable") from None
    if result.returncode:
        raise RuntimeError(f"Signing or verification failed in {command[0]}")
    return result


def _seal(bundle, identity, grants, leaf, team, parent=None):
    flags = []
    if parent:
        direction, expected, rule = parent
        rule.write_bytes(plistlib.dumps({"signing-identifier": expected, "team-identifier": team}))
        _invoke("codesign", "--validate-constraint", rule)
        flags = ["--launch-constraint-" + direction.lower(), rule]
    try:
        _invoke("codesign", "--force", "--sign", leaf, "--timestamp=none", "--options", "runtime",
                "-i", identity, "--entitlements", grants, "--enforce-constraint-validity", *flags, bundle)
    finally:
        if parent:
            rule.unlink()
    # Require the existing local signing leaf on every role. The rule
    # on the responsible app or parent uses its team and role together.
    requirement = (f'identifier "{identity}" and anchor apple generic and certificate leaf = H"{leaf}"'
                   f' and certificate leaf[subject.OU] = "{team}"'
                   ' and certificate 1[field.1.2.840.113635.100.6.2.1] exists')
    _invoke("codesign", "--verify", "--strict", "-R=" + requirement, bundle)
    report = _invoke("codesign", "--display", "--verbose=4", bundle)
    if parent:
        check_constraint(report.stderr, report.stdout, direction, expected, team)
    hashes = re.findall(r"^CDHash=([a-f0-9]{40})$", report.stderr, re.M)
    if len(hashes) != 1:
        raise ValueError("Missing or ambiguous nested pin")
    return hashes[0]


def check_copy(app, identifier, leaf, verify_bundle, expected):
    roles = configurations(app)
    check_pins(roles, leaf, None)
    team = roles["Broker"]["DevelopmentTeam"]
    with tempfile.TemporaryDirectory(dir=app.parent) as folder:
        clone = Path(folder) / "Browser.app"
        rule = Path(folder) / "role.plist"
        shutil.copytree(app, clone)
        for name, tool, suffix in (("Launcher", "Raster", ".raster"), ("Broker", "Controlled", ".child")):
            service = clone / "Contents/XPCServices" / (name + ".xpc")
            role = identifier + "." + name.lower()
            child = service / "Contents/MacOS" / tool
            digest = _seal(child, role + suffix, INHERIT, leaf, team, ("Parent", role, rule))
            change(service, "NestedCDHash", digest)
            digest = _seal(service, role, SANDBOX, leaf, team, ("Responsible", identifier, rule))
            change(clone, PINS[name], digest)
        _seal(clone, identifier, SANDBOX, leaf, team)
        check_pins(configurations(clone), leaf, None)
        verify_bundle(clone, identifier)
        result = subprocess.run([clone / "Contents/MacOS/Browser"], cwd="/", env={},
                                stdin=subprocess.DEVNULL, capture_output=True, timeout=90)
        if result.returncode or not expected or result.stdout != expected:
            raise ValueError("Constrained session did not reproduce the ordinary signed result")
        verify_bundle(clone, identifier)
        print("Verified all four team and role constraints and matched the signed session")
