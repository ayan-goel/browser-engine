"""Change only the expected caller identity in a private service copy."""
from pathlib import Path
import plistlib
import re
import shutil
import subprocess
import tempfile

ZERO = "0" * 40
ROLES = {"Broker": "BrokerCDHash", "Launcher": "NestedCDHash"}


def check_pins(roles, leaf, changed):
    # Compare the bundle data against the build's selected identity. A
    # signed plist must never decide which identity the test signs with.
    if not re.fullmatch("[0-9A-F]{40}", leaf) or leaf == ZERO or roles.keys() != ROLES.keys():
        raise ValueError("Unexpected signer selection")
    if changed is not None and changed not in ROLES:
        raise ValueError("Unknown service")
    team = roles["Broker"]["DevelopmentTeam"]
    for role, config in roles.items():
        if not re.fullmatch("[A-Z0-9]{10}", team) or config["DevelopmentTeam"] != team:
            raise ValueError("Unexpected service team")
        if config["DevelopmentLeaf"] != (ZERO if role == changed else leaf):
            raise ValueError("Unexpected service pin")


def check_receipt(role, status, output):
    # A timeout, a crash and a different service's refusal all fail here.
    if status != 0 or output != f"{role} rejected caller before commit\n".encode():
        raise ValueError("Missing or ambiguous rejection receipt")


def configurations(app):
    return {name: plistlib.loads((app / "Contents/XPCServices" / f"{name}.xpc" /
                                 "Contents/Info.plist").read_bytes()) for name in ROLES}


def change(bundle, key, value):
    subprocess.run(["plutil", "-replace", key, "-string", value, bundle / "Contents/Info.plist"],
                   check=True, timeout=10)


def reseal(bundle, identifier, leaf):
    # The actual signer, runtime flags and sandbox stay unchanged. Avoid
    # exposing certificate identifiers in command failure diagnostics.
    result = subprocess.run(["codesign", "--force", "--timestamp=none", "--sign", leaf,
                             "--options", "runtime", "-i", identifier, "--entitlements",
                             "crates/platform-macos/Bundle/Browser.entitlements", bundle],
                            capture_output=True)
    if result.returncode:
        raise RuntimeError("Control signing failed")


def controls(app, identifier, leaf, verify):
    original = configurations(app)
    check_pins(original, leaf, None)
    for role, key in ROLES.items():
        with tempfile.TemporaryDirectory(dir=app.parent) as folder:
            clone = Path(folder) / "Browser.app"
            shutil.copytree(app, clone)
            service = clone / "Contents/XPCServices" / f"{role}.xpc"
            change(service, "DevelopmentLeaf", ZERO)
            reseal(service, identifier + "." + role.lower(), leaf)
            # Rebind the enclosing pin so the connection reaches the
            # intended service even though its own code directory changed.
            response = subprocess.run(["codesign", "-dvvv", service], check=True, capture_output=True)
            digest, = re.findall(r"^CDHash=([0-9a-f]{40})$", response.stderr.decode(), re.M)
            change(clone, key, digest)
            reseal(clone, identifier, leaf)
            verify(clone, identifier)
            configs = configurations(clone)
            check_pins(configs, leaf, role)
            configs[role]["DevelopmentLeaf"] = leaf
            if configs != original:
                raise ValueError("Unrelated service settings changed")
            result = subprocess.run([clone / "Contents/MacOS/Browser"], cwd="/", env={},
                                    timeout=15, stdin=subprocess.DEVNULL, capture_output=True)
            check_receipt(role, result.returncode, result.stdout)
            print(result.stdout.decode().strip())
