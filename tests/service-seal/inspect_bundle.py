"""Verify both XPC directions statically before the offscreen fixture runs."""
from pathlib import Path
import plistlib
import subprocess
import sys
from uuid import UUID

from metadata import PINS, check_constraint, check_pair

tests = Path(__file__).resolve().parents[1]
sys.path[:0] = [str(tests / "packaged"), str(tests / "composition")]
from verify import SANDBOX, check, signature
from linkage import inspect


def info(bundle, name, identifier):
    settings = plistlib.loads((bundle / "Contents/Info.plist").read_bytes())
    check(settings["CFBundleExecutable"] == name, "Unexpected executable")
    check(settings["CFBundleIdentifier"] == identifier, "Unexpected bundle identifier")
    inspect(bundle / "Contents/MacOS" / name)
    return settings


def observe(path, identifier, slot=None, expected=None):
    grants = {SANDBOX}
    if slot == "Parent":
        grants.add("com.apple.security.inherit")
        inspect(path)
    digest = signature(path, identifier, grants)
    report = subprocess.run(["codesign", "--display", "--verbose=4", path],
                            capture_output=True, text=True, check=True)
    check("Signature=adhoc" in report.stderr.splitlines(), "Expected ad hoc signing")
    if slot:
        check_constraint(report.stderr, report.stdout, slot, expected)
    else:
        check(not report.stdout and "Constraints" not in report.stderr, "Unexpected host constraint")
    print(identifier, digest, slot or "Host")
    return digest


def verify(path, rule):
    # A successful static match only describes the sealed local files.
    # The OS-managed connection applies its own peer checks at runtime.
    subprocess.run(["codesign", "--verify", "--strict", "-R=" + rule, path], check=True)


def audit(app, build):
    check(str(UUID(build)).upper() == build, "Unexpected build UUID")
    client = "local.browser-engine.raster-" + build
    host = info(app, "Browser", client)
    observe(app, client)
    verify(app, f'identifier "{client}" and info[StudyBuild] = "{build}"')
    for name, tool, suffix in (("Launcher", "Raster", "raster"), ("Broker", "Controlled", "child")):
        bundle = app / "Contents/XPCServices" / (name + ".xpc")
        service = client + "." + name.lower()
        settings = info(bundle, name, service)
        check(settings["CFBundlePackageType"] == "XPC!" and
              settings["XPCService"] == {"ServiceType": "Application", "RunLoopType": "NSRunLoop"},
              "Unexpected service configuration")
        nested = bundle / "Contents/MacOS" / tool
        child = service + "." + suffix
        service_hash = observe(bundle, service, "Responsible", client)
        tool_hash = observe(nested, child, "Parent", service)
        check_pair(build, host, settings, name, service_hash, tool_hash)
        verify(bundle, f'identifier "{service}" and cdhash H"{host[PINS[name]]}"')
        verify(nested, f'identifier "{child}" and cdhash H"{settings["NestedCDHash"]}"')
    print("Verified four embedded constraints, caller pairing and four exact nested pins")


if __name__ == "__main__":
    audit(Path(sys.argv[1]) / "Browser.app", sys.argv[2])
