"""Check the five signed roles of the trial app: grants, pins, socket code."""
from pathlib import Path
import plistlib
import subprocess
import sys

SANDBOX = "com.apple.security.app-sandbox"
INHERIT = "com.apple.security.inherit"
CLIENT = "com.apple.security.network.client"
# The real child prints this on a refused launch, so it survives stripping.
MARK = b"browser-engine network child"


def roles(app, identifier, child, trial):
    """The whole contract. Only a trial's broker service may hold the grant."""
    broker = app / "Contents/XPCServices/Broker.xpc"
    launcher = app / "Contents/XPCServices/Launcher.xpc"
    tool = "Network" if child == "sockets" else "Controlled"
    return {
        "app": (app, app / "Contents/MacOS/Browser", identifier, {SANDBOX}),
        "broker": (broker, broker / "Contents/MacOS/Broker", identifier + ".broker",
                   {SANDBOX, CLIENT} if trial else {SANDBOX}),
        "child": (None, broker / "Contents/MacOS" / tool, identifier + ".broker.child", {SANDBOX, INHERIT}),
        "launcher": (launcher, launcher / "Contents/MacOS/Launcher", identifier + ".launcher", {SANDBOX}),
        "raster": (None, launcher / "Contents/MacOS/Raster", identifier + ".launcher.raster", {SANDBOX, INHERIT}),
    }


def judge(role, actual, fields, name, grants):
    # INVARIANT: compare the whole set. An extra grant must fail even when
    # every sampled denial still passes.
    if set(actual) != grants or any(value is not True for value in actual.values()):
        raise SystemExit(f"{role} grants {sorted(actual)}")
    if f"Identifier={name}" not in fields:
        raise SystemExit(f"{role} identifier")
    if not any("flags=" in field and "runtime" in field for field in fields):
        raise SystemExit(f"{role} hardening")
    [value] = [field[7:] for field in fields if field.startswith("CDHash=")]
    return value


def pins(infos, hashes):
    expected = {("app", "NestedCDHash"): "launcher", ("app", "BrokerCDHash"): "broker",
                ("launcher", "NestedCDHash"): "raster", ("broker", "NestedCDHash"): "child"}
    for (holder, key), role in expected.items():
        if infos[holder].get(key) != hashes[role]:
            raise SystemExit(f"{holder} does not pin {role}")
    build = infos["app"].get("StudyBuild")
    if not build or any(infos[role].get("ClientBuild") != build for role in ("broker", "launcher")):
        raise SystemExit("a service belongs to another build")


def main():
    app, identifier, child = Path(sys.argv[1]), sys.argv[2], sys.argv[3]
    if sys.argv[4:] not in ([], ["--trial"]) or (sys.argv[4:] and child != "sockets"):
        raise SystemExit(2)
    table = roles(app, identifier, child, bool(sys.argv[4:]))
    programs = {path for path in app.rglob("MacOS/*")}
    if programs != {binary for _, binary, _, _ in table.values()}:
        raise SystemExit("unexpected programs in the bundle")
    hashes, infos = {}, {}
    for role, (bundle, binary, name, grants) in table.items():
        shown = subprocess.run(["codesign", "-dvvv", "--entitlements", "-", "--xml", binary],
                               check=True, capture_output=True)
        hashes[role] = judge(role, plistlib.loads(shown.stdout), shown.stderr.decode().splitlines(), name, grants)
        if bundle:
            infos[role] = plistlib.loads((bundle / "Contents/Info.plist").read_bytes())
        # Socket code belongs to one program of one variant and nowhere else.
        if (MARK in binary.read_bytes()) is not (role == "child" and child == "sockets"):
            raise SystemExit(f"{role} socket code")
        linked = subprocess.run(["otool", "-L", binary], check=True, capture_output=True, text=True).stdout
        for line in linked.splitlines()[1:]:
            if not line.strip().startswith(("/usr/lib/", "/System/Library/")) or "WebKit" in line:
                raise SystemExit(f"{role} library {line.strip()}")
    pins(infos, hashes)
    print(f"Checked five roles, exact grants, four pins and socket code ({child}). App {hashes['app']}")


if __name__ == "__main__":
    main()
