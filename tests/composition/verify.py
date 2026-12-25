"""Check the complete signed offline process tree before running the session."""
from pathlib import Path
import json
import os
import plistlib
import subprocess
import sys

import artifacts
import linkage
import load
from access import controls as access
from pins import controls, configurations, check_pins

app = Path(sys.argv[1])
identifier = sys.argv[2]
instrumented = sys.argv[3:] == ["--access"]
development = identifier == "local.browser-engine.rust.signedpages"
counted = sys.argv[3:] == ["--counted"]
evidence = development and len(sys.argv) == 5 and sys.argv[3] == "--evidence"
team_seal = development and sys.argv[3:] == ["--team-seal"]
if sys.argv[3:] and not counted and not team_seal and not evidence and not (instrumented and (development or identifier == "local.browser-engine.rust")):
    raise SystemExit("Unexpected composition mode")
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "packaged"))
from verify import SANDBOX, check, signature


def info(path):
    return plistlib.loads((path / "Contents/Info.plist").read_bytes())


def check_role(bundle, name):
    config = info(bundle)
    fields = {key: config[key] for key in ("CompositionAccessRoot", "CompositionAccessPort") if key in config}
    check("AccessRoot" not in config and "AccessPort" not in config, "Unexpected study fields")
    expected = {}
    if instrumented:
        expected = {"CompositionAccessRoot": os.environ["STUDY_ROOT"],
                    "CompositionAccessPort": os.environ["STUDY_PORT"]}
    check(fields == expected, "Unexpected access coordinates")
    check(config["CFBundleExecutable"] == name, "Unexpected executable")
    check_link(bundle / "Contents/MacOS" / name)


def check_link(executable):
    linkage.inspect(executable)
    symbols = set(subprocess.check_output(["nm", "-u", executable]).split())
    access.check_artifact(executable.name, symbols, executable.read_bytes(), instrumented)
    if executable.name in {"Launcher", "Broker"}:
        access.check_owner(symbols)
    if executable.name in {"Browser", "Launcher", "Broker"}:
        # The question and its answer exist in the counted copy only.
        check((b"launchCounts" in executable.read_bytes()) == counted, "Unexpected launch counters")
    if not instrumented:
        # A page can only come from the worker. No other role holds the guest.
        guest = Path("target/renderer.wasm").read_bytes()
        artifacts.artifact(executable.name, "arm64", executable.read_bytes(), guest)


def verify_bundle(app, identifier):
    signature(app, identifier, {SANDBOX})
    check_role(app, "Browser")
    for name, pin, tool, suffix in [
        ("Launcher", "NestedCDHash", "Raster", ".raster"),
        ("Broker", "BrokerCDHash", "Controlled", ".child"),
    ]:
        service = app / "Contents/XPCServices" / (name + ".xpc")
        child = service / "Contents/MacOS" / tool
        check_role(service, name)
        check_link(child)
        role = identifier + "." + name.lower()
        check(signature(service, role, {SANDBOX}) == info(app)[pin], "Incorrect service seal")
        expected = {SANDBOX, "com.apple.security.inherit"}
        check(signature(child, role + suffix, expected) == info(service)["NestedCDHash"], "Wrong tool seal")
        check(info(service)["ClientBuild"] == info(app)["StudyBuild"], "Wrong caller build")


verify_bundle(app, identifier)
leaf = sys.stdin.read().strip()
if development:
    check_pins(configurations(app), leaf, None)
else:
    check(identifier == "local.browser-engine.rust" and leaf == "-", "Unexpected signing mode")

if counted:
    print(load.check(app, True))
    raise SystemExit

if evidence:
    before = artifacts.observe(app, sys.argv[4])
run = subprocess.run([app / "Contents/MacOS/Browser"], check=True, timeout=90,
                     env={}, stdin=subprocess.DEVNULL, cwd="/", stdout=subprocess.PIPE)
if instrumented:
    access.check_receipt(run.returncode, run.stdout)
sys.stdout.buffer.write(run.stdout)
if not instrumented:
    print(load.check(app, False))

if development:
    controls(app, identifier, leaf, verify_bundle)

if evidence:
    # The caller mismatch controls sign only clones. Recheck the original
    # seal and bytes after both controls before publishing any hashes.
    verify_bundle(app, identifier)
    check(before == artifacts.observe(app, sys.argv[4]), "Artifact evidence changed")
    print("ARTIFACTS " + json.dumps(before, sort_keys=True))


if team_seal:
    # The ordinary package and its two caller checks must pass first.
    sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "service-seal"))
    from team import check_copy
    check_copy(app, identifier, leaf, verify_bundle, run.stdout)
