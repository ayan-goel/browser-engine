"""Exercise the separately signed offline renderer with the same-ID wrong signer."""
import plistlib
import re
import shutil
import subprocess
import tempfile
from pathlib import Path

from verify import ENTITLEMENTS, RASTER, SANDBOX, SERVICE, check, execute, pin, sign, signature, tab

IDENTIFIER = "local.browser-engine.rust.signedcheck"
app = Path("target/development/Browser.app").resolve()
service = app / SERVICE
child = service / RASTER


def info(path):
    return plistlib.loads((path / "Contents/Info.plist").read_bytes())


def matches(path, rule):
    # Check each bundle independently. Never print identity details or
    # infer a signer refusal from a client timeout.
    result = subprocess.run(["codesign", "--verify", "--strict", "-R=" + rule, path],
                            capture_output=True, timeout=10)
    return result.returncode == 0


config = info(service)
leaf, team = config["DevelopmentLeaf"], config["DevelopmentTeam"]
check(re.fullmatch("[0-9A-F]{40}", leaf) and re.fullmatch("[0-9A-Z]{10}", team), "Invalid pin")
rule = (f'anchor apple generic and certificate leaf = H"{leaf}" and '
        f'certificate leaf[subject.OU] = "{team}" and '
        'certificate 1[field.1.2.840.113635.100.6.2.1] exists')
pair = f'identifier "{IDENTIFIER}" and info[StudyBuild] = "{config["ClientBuild"]}"'
signature(app, IDENTIFIER, {SANDBOX})
launcher_hash = signature(service, IDENTIFIER + ".launcher", {SANDBOX})
tool_hash = signature(child, IDENTIFIER + ".launcher.raster", {SANDBOX, "com.apple.security.inherit"})
check(launcher_hash == info(app)["NestedCDHash"] and tool_hash == config["NestedCDHash"], "Pairing")
check(all(matches(item, rule) for item in (app, service, child)), "Wrong development signer")
check(matches(app, pair), "Build mismatch")
execute(app, 3, 0)
tab(app, "--verify-renderer-active", b"Explicit recovery drew a fresh frame on the same launcher")
with tempfile.TemporaryDirectory(dir=app.parent) as work:
    other = Path(work) / "Browser.app"
    shutil.copytree(app, other)
    sign(other, IDENTIFIER)
    check(signature(other / SERVICE, IDENTIFIER + ".launcher", {SANDBOX}) == launcher_hash,
          "Service changed during control")
    check(matches(other, pair) and not matches(other, rule), "Signer control invalid")
    # Do not launch a differently signed program against an existing
    # sandbox container. The ad hoc control above is static only.


def seal(bundle, identifier):
    subprocess.run(["codesign", "--force", "--timestamp=none", "--sign", leaf, "--options",
                    "runtime", "-i", identifier, "--entitlements", ENTITLEMENTS, bundle],
                   check=True, capture_output=True)
    return signature(bundle, identifier, {SANDBOX})


with tempfile.TemporaryDirectory(dir=app.parent) as work:
    other = Path(work) / "Browser.app"
    shutil.copytree(app, other)
    # Change only the launcher's expected certificate. Keep actual signers,
    # roles and build identifiers constant across the runtime control.
    wrong = "0" * 40
    subprocess.run(["plutil", "-replace", "DevelopmentLeaf", "-string", wrong,
                    other / SERVICE / "Contents/Info.plist"], check=True)
    pin(other, seal(other / SERVICE, IDENTIFIER + ".launcher"))
    seal(other, IDENTIFIER)
    check(matches(other, pair) and matches(other, rule), "Caller identity changed")
    check(not matches(other, rule.replace(leaf, wrong)), "Invalid counterexample")
    execute(other, 0, 1, b"Renderer connection interrupted")
print("Developer-signed renderer verified, wrong leaf pin refused")
