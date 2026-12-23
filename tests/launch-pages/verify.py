"""Check an ad hoc, offline fixture client and its nested code."""
from pathlib import Path
import plistlib
import shutil
import subprocess
import sys
import tempfile
import uuid

sys.path.insert(0, str(Path("tests/packaged").resolve()))
from verify import BROWSER, IDENTIFIER, RASTER, SANDBOX, SERVICE, pin, sign, signature


def run(bundle, *args):
    subprocess.run([bundle / BROWSER, *args], check=True, cwd="/", env={},
                   stdin=subprocess.DEVNULL, timeout=40)


app = Path(sys.argv[1])
service = app / SERVICE
signature(app, IDENTIFIER, {SANDBOX})
launcher = signature(service, IDENTIFIER + ".launcher", {SANDBOX})
signature(service / RASTER, IDENTIFIER + ".launcher.raster", {SANDBOX, "com.apple.security.inherit"})
if sys.argv[2:] == ["--bound-raster"]:
    # An opt-in build must never link the legacy owner, even as an error path.
    symbols = subprocess.check_output(["nm", "-u", service / "Contents/MacOS/Launcher"])
    if any(name in symbols for name in (b"_posix_spawn", b"_wait4", b"_waitpid", b"_kill", b"_proc_pidinfo")):
        raise SystemExit("Unexpected child ownership or private sampler")
    if b"launchRequirement" not in symbols or b"_getrusage" not in symbols:
        raise SystemExit("Missing launch binding or resource checks")
run(app, "admission")
run(app)

# Preserve a separate bundle for every mismatch. Re-sign only its parents
# so an unrelated invalid seal cannot explain the expected rejection.
for case in ("client", "launcher", "untrusted"):
    with tempfile.TemporaryDirectory(dir=app.parent) as folder:
        clone = Path(folder) / "Browser.app"
        shutil.copytree(app, clone)
        if case == "client":
            info = clone / "Contents/Info.plist"
            changed = str(uuid.uuid4()).upper()
            subprocess.run(["plutil", "-replace", "StudyBuild", "-string", changed, info], check=True)
            expected = plistlib.loads((service / "Contents/Info.plist").read_bytes())["ClientBuild"]
            if plistlib.loads(info.read_bytes())["StudyBuild"] == expected:
                raise SystemExit("Caller build unchanged")
            if signature(clone / SERVICE, IDENTIFIER + ".launcher", {SANDBOX}) != launcher:
                raise SystemExit("Unexpected service change")
        elif case == "launcher":
            pin(clone, "0" * 40)
        else:
            pin(clone / SERVICE, "0" * 40)
            pin(clone, sign(clone / SERVICE, IDENTIFIER + ".launcher"))
        sign(clone, IDENTIFIER)
        run(clone, case)
