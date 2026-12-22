"""Verify the offline package and test isolated copies with one changed pin or receipt."""
from pathlib import Path
import plistlib
import re
import shutil
import subprocess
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
        symbols = subprocess.check_output(["nm", "-u", path])
        check(b"_proc_pidinfo" not in symbols, "Private sampler")
    check((APP / "Contents/Resources/OFL.txt").read_bytes() ==
          Path("crates/engine/src/font/fixture/OFL.txt").read_bytes(), "Missing font license")
    execute(APP, 3, 0)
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


if __name__ == "__main__":
    verify()
