"""Check the three signed roles, their grants, pins and linkage."""
from pathlib import Path
import plistlib
import subprocess
import sys

app, identifier = Path(sys.argv[1]), sys.argv[2]
service = app / "Contents/XPCServices/LocalPages.xpc"
SANDBOX = "com.apple.security.app-sandbox"
PICKED = "com.apple.security.files.user-selected.read-only"
INHERIT = "com.apple.security.inherit"
ROLES = {
    "host": (app, app / "Contents/MacOS/Browser", identifier, {SANDBOX, PICKED}),
    "service": (service, service / "Contents/MacOS/LocalPages", identifier + ".pages", {SANDBOX}),
    "worker": (None, service / "Contents/MacOS/LocalPage", identifier + ".page", {SANDBOX, INHERIT}),
}


def output(*command):
    return subprocess.run(command, check=True, capture_output=True)


def check(condition, message):
    if not condition:
        raise SystemExit(message)


hashes, infos = {}, {}
for role, (bundle, binary, name, grants) in ROLES.items():
    shown = output("codesign", "-dvvv", "--entitlements", "-", "--xml", binary)
    # INVARIANT: compare the whole set. An extra grant must fail even when
    # every sampled denial still passes.
    actual = plistlib.loads(shown.stdout)
    check(set(actual) == grants and all(v is True for v in actual.values()), f"{role} grants")
    fields = shown.stderr.decode().splitlines()
    check(f"Identifier={name}" in fields, f"{role} identifier")
    check(any("flags=" in f and "runtime" in f for f in fields), f"{role} hardening")
    [hashes[role]] = [f[7:] for f in fields if f.startswith("CDHash=")]
    if bundle:
        infos[role] = plistlib.loads((bundle / "Contents/Info.plist").read_bytes())
    libraries = output("otool", "-L", binary).stdout.decode().splitlines()[1:]
    check(all(line.strip().startswith(("/usr/lib/", "/System/Library/")) for line in libraries),
          f"{role} library path")
    check(not any(word in line for line in libraries for word in ("WebKit", "WebCore", "JavaScriptCore")),
          f"{role} engine")
    # The VM belongs to the worker alone. Its own symbols name it.
    symbols = subprocess.run(["nm", binary], capture_output=True).stdout
    check((b"be_queue_state" in symbols) is (role == "worker"), f"{role} VM linkage")
check(infos["host"]["PagesCDHash"] == hashes["service"], "service pin")
check(infos["service"]["WorkerCDHash"] == hashes["worker"], "worker pin")
print("Checked three roles, exact grants, two pins and VM linkage.")
