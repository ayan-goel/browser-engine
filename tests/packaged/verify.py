"""Verify the offline package and test isolated copies with one changed pin or receipt."""
from pathlib import Path
import base64
import plistlib
import re
import shutil
import subprocess
import sys
import tempfile
import uuid

APP = Path("target/isolated/Browser.app").resolve()
SERVICE = Path("Contents/XPCServices/Launcher.xpc")
RASTER = Path("Contents/MacOS/Raster")
BROWSER = Path("Contents/MacOS/Browser")
IDENTIFIER = "local.browser-engine.rust"
SANDBOX = "com.apple.security.app-sandbox"
ENTITLEMENTS = Path("crates/platform-macos/Bundle/Browser.entitlements")


def check(condition, message):
    if not condition:
        raise SystemExit(message)


def signature(bundle, identity, expected):
    subprocess.run(["codesign", "--verify", "--deep", "--strict", bundle], check=True)
    info = subprocess.run(["codesign", "-dvvv", "--entitlements", "-", "--xml", bundle],
                          check=True, capture_output=True)
    grants = plistlib.loads(info.stdout)
    check(set(grants) == expected and all(v is True for v in grants.values()), "Unexpected grants")
    fields = info.stderr.decode().splitlines()
    check(f"Identifier={identity}" in fields, "Unexpected identifier")
    check(any("flags=" in field and "runtime" in field for field in fields), "Missing hardening")
    hashes = [field[7:] for field in fields if field.startswith("CDHash=")]
    check(len(hashes) == 1 and re.fullmatch("[0-9a-f]{40}", hashes[0]), "Missing hash")
    return hashes[0]


def pin(bundle, digest):
    subprocess.run(["plutil", "-replace", "NestedCDHash", "-string", digest,
                    bundle / "Contents/Info.plist"], check=True)


def sign(path, identifier):
    subprocess.run(["codesign", "--force", "--sign", "-", "--options", "runtime",
                    "-i", identifier, "--entitlements", ENTITLEMENTS, path], check=True)
    return signature(path, identifier, {SANDBOX})


def execute(app, count, status, reason=None):
    # The diagnostic consumes only its own signed resources. Keep all
    # diagnostics local and reject a timeout, signal or unexpected receipt.
    run = subprocess.run([app / BROWSER, "--verify-renderer"], cwd="/", env={},
                         stdin=subprocess.DEVNULL, capture_output=True, timeout=18)
    lines = run.stdout.splitlines()
    check(run.returncode == status and len(lines) == count, f"Wrong result for {app.parent.name}")
    if reason:
        check(reason in run.stderr.splitlines(), "Wrong rejection reason")
    for seq, line in enumerate(lines, 1):
        size = (app / f"Contents/Resources/page-{seq}.reply").stat().st_size
        prefix = f"Renderer operation {seq} matched {size} bytes in ".encode()
        check(line.startswith(prefix) and line.endswith(b" ns"), "Missing receipt")
        elapsed = int(line[len(prefix):-3])
        check(0 < elapsed < 5_000_000_000, "Deadline missed")
        print(line.decode())


def tab(app, mode, expected):
    run = subprocess.run([app / BROWSER, mode], cwd="/", env={},
                         stdin=subprocess.DEVNULL, capture_output=True, timeout=22)
    lines = run.stdout.splitlines()
    refused = expected == b"Packaged tab retained its original document"
    stopped = mode == "--verify-renderer-active"
    if stopped:
        check(len(lines) == 7 and lines[2] == b"Active renderer stopped and reaped",
              "Stop must complete before manual recovery")
        for row, line in enumerate(lines[3:6], 4):
            check(line.startswith(f"Renderer operation {row} matched ".encode()), "Missing fresh reply")
        check(lines[-1] == expected, "Missing recovered document")
        del lines[2:6]
    if refused:
        check(b"Renderer reply rejected" in run.stderr.splitlines(), "Missing tab rejection")
    if expected == b"Packaged tab committed and drew the isolated page":
        check(len(lines) == 6, "Missing packaged captures")
        captures = []
        for label, line in zip(("top", "end"), lines[3:5]):
            name, encoded = line.split(b" ", 1)
            data = base64.b64decode(encoded, validate=True)
            check(name == f"packaged-{label}".encode() and len(data) <= 8 << 20 and
                  data.startswith(b"\x89PNG\r\n\x1a\n"), "Wrong capture")
            captures.append(data)
            (APP.parent / f"packaged-{label}.png").write_bytes(data)
        check(captures[0] != captures[1], "Scrolling left the same frame")
        del lines[3:5]
    check(run.returncode == 0 and len(lines) == (3 if refused or stopped else 4) and lines[-1] == expected,
          f"Packaged tab failed for {mode}")
    # A stop after delivery must discard a fully verified result. A missing operation cannot
    # count as a successful cancellation.
    for seq, line in enumerate(lines[:-1], 1):
        check(line.startswith(f"Renderer operation {seq} matched ".encode()), "Missing tab reply")
    print(expected.decode())


def verify():
    service = APP / SERVICE
    tool = service / RASTER
    signature(APP, IDENTIFIER, {SANDBOX})
    child = signature(tool, IDENTIFIER + ".launcher.raster", {SANDBOX, "com.apple.security.inherit"})
    launcher = signature(service, IDENTIFIER + ".launcher", {SANDBOX})
    for bundle, expected in [(APP, launcher), (service, child)]:
        info = plistlib.loads((bundle / "Contents/Info.plist").read_bytes())
        check(info["NestedCDHash"] == expected, "Wrong pin")
    owner = service / "Contents/MacOS/Launcher"
    api = set(subprocess.check_output(["nm", "-gU", owner]).split())
    check(b"_render_once" in api and b"_run_child" not in api, "Unexpected launcher interface")
    imports = set(subprocess.check_output(["nm", "-u", tool]).split())
    check({b"_getrusage", b"_getrlimit", b"_setrlimit"} <= imports, "Missing resource controls")
    check(not imports.intersection({b"_connect", b"_socket", b"_bind", b"_posix_spawn", b"_fork"}),
          "Unexpected renderer imports")
    for path in [APP / BROWSER, owner, tool]:
        subprocess.run([sys.executable, "-B", "tests/composition/linkage.py", "browser", path], check=True)
        symbols = subprocess.check_output(["nm", "-u", path])
        check(b"_proc_pidinfo" not in symbols, "Private sampler")
    check((APP / "Contents/Resources/OFL.txt").read_bytes() ==
          Path("crates/engine/src/font/fixture/OFL.txt").read_bytes(), "Missing font license")
    execute(APP, 3, 0)
    tab(APP, "--verify-renderer-tab", b"Packaged tab committed and drew the isolated page")
    tab(APP, "--verify-renderer-stop", b"Packaged tab discarded late pixels")
    tab(APP, "--verify-renderer-active", b"Explicit recovery drew a fresh frame on the same launcher")
    tab(APP, "--verify-renderer-close", b"Reopened tab discarded late pixels")
    for mode, reason in [
        ("client", b"Renderer connection interrupted"),
        ("launcher", b"Renderer service identity rejected"),
        ("raster", b"Raster identity rejected"),
        ("reply", b"Renderer reply rejected"),
    ]:
        with tempfile.TemporaryDirectory(dir=APP.parent) as temp:
            clone = Path(temp) / "Browser.app"
            shutil.copytree(APP, clone)
            if mode == "client":
                # Only the client build changes. An interruption without
                # this positive proof of the mismatch is inconclusive.
                info = clone / "Contents/Info.plist"
                wanted = plistlib.loads((clone / SERVICE / "Contents/Info.plist").read_bytes())["ClientBuild"]
                subprocess.run(["plutil", "-replace", "StudyBuild", "-string", str(uuid.uuid4()).upper(),
                                info], check=True)
                check(plistlib.loads(info.read_bytes())["StudyBuild"] != wanted, "Same build")
                check(signature(clone / SERVICE, IDENTIFIER + ".launcher", {SANDBOX}) == launcher,
                      "Launcher changed")
            elif mode == "launcher":
                pin(clone, "0" * 40)
            elif mode == "raster":
                pin(clone / SERVICE, "0" * 40)
                pin(clone, sign(clone / SERVICE, IDENTIFIER + ".launcher"))
            else:
                # Preserve the type, length and first pixel. Compare the
                # whole raster, including this changed interior pixel.
                file = clone / "Contents/Resources/page-3.reply"
                data = bytearray(file.read_bytes())
                data[36 + 1024 * 4 + 128] ^= 1
                file.write_bytes(data)
            sign(clone, IDENTIFIER)
            execute(clone, 2 if mode == "reply" else 0, 1, reason)
            print(f"Packaged renderer rejected {mode} mismatch")
            if mode == "reply":
                tab(clone, "--verify-renderer-tab", b"Packaged tab retained its original document")


if __name__ == "__main__":
    verify()
