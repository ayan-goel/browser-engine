"""Check an ad hoc, offline fixture client and its nested code."""
from pathlib import Path
import os
import plistlib
import shutil
import subprocess
import sys
import tempfile
import uuid

sys.path.insert(0, str(Path("tests/packaged").resolve()))
from verify import BROWSER, RASTER, SANDBOX, SERVICE, pin, sign, signature


def run(bundle, *args):
    subprocess.run([bundle / BROWSER, *args], check=True, cwd="/", env={},
                   stdin=subprocess.DEVNULL, timeout=40)


app = Path(sys.argv[1])
IDENTIFIER, kind = sys.argv[2:4]
service = app / SERVICE
signature(app, IDENTIFIER, {SANDBOX})
launcher = signature(service, IDENTIFIER + ".launcher", {SANDBOX})
signature(service / RASTER, IDENTIFIER + ".launcher.raster", {SANDBOX, "com.apple.security.inherit"})
for role in [service / RASTER, service / "Contents/MacOS/Launcher"]:
    if (b"V4-paint" in role.read_bytes()) != (kind == "paint"):
        raise SystemExit("Unexpected paint check build")
symbols = subprocess.check_output(["nm", "-u", service / "Contents/MacOS/Launcher"])
if sys.argv[4:] == ["--bound-raster"]:
    # An opt-in build must never link the legacy owner, even as an error path.
    if any(name in symbols for name in (b"_posix_spawn", b"_wait4", b"_waitpid", b"_kill", b"_proc_pidinfo")):
        raise SystemExit("Unexpected child ownership or private sampler")
    if b"launchRequirement" not in symbols or b"_getrusage" not in symbols:
        raise SystemExit("Missing launch binding or resource checks")
else:
    # These direct imports check the selected owner only. They cannot
    # exclude an unrelated framework waiter or a changed disposition.
    imports = set(symbols.split())
    if not {b"_wait4", b"_posix_spawn", b"_sigaction", b"_kill", b"_kevent",
            b"_SecCodeCopyGuestWithAttributes"} <= imports:
        raise SystemExit("Missing ordinary child supervision")
    if imports.intersection({b"_wait", b"_waitpid", b"_waitid", b"_proc_pidinfo"}):
        raise SystemExit("Unexpected wait or private sampler")
if kind == "paint":
    run(app, "paint", *sys.argv[4:])
    # Give the holder the only write end and keep the signed witness alive.
    # Unexpected holder death, a missed checkpoint or a late reply fails.
    reader, writer = os.pipe()
    with subprocess.Popen([app / BROWSER, "hold"], cwd="/", env={}, stdin=subprocess.PIPE,
                          stdout=writer) as holder:
        os.close(writer)
        try:
            subprocess.run([app / BROWSER, "loss", *sys.argv[4:]], cwd="/", env={},
                           stdin=reader, stdout=holder.stdin, check=True, timeout=18)
        finally:
            os.close(reader)
            holder.stdin.close()
        if holder.wait(timeout=5) != 73:
            raise SystemExit("Expected abrupt lease loss during paint")
    print("Verified resistant paint Stop and lease loss with",
          "quarantine" if sys.argv[4:] else "exact recovery")
    sys.exit(0)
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
