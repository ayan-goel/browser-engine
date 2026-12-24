"""Run the signed package's checks and one copy with a changed worker."""
import base64
import os
from pathlib import Path
import shutil
import socket
import subprocess
import sys
import tempfile

out = Path("target/local-file-checks").resolve()
app = out / "Browser.app"
worker = Path("Contents/XPCServices/LocalPages.xpc/Contents/MacOS/LocalPage")


def run(binary, *args):
    done = subprocess.run([binary / "Contents/MacOS/Browser", *args], cwd="/", env={},
                          stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=110)
    for line in done.stdout.splitlines():
        if line.startswith("capture "):
            _, name, data = line.split(" ")
            (out / f"{name}.png").write_bytes(base64.b64decode(data, validate=True))
        else:
            print(line)
    if done.returncode or not done.stdout.endswith("Local file checks passed.\n"):
        raise SystemExit(f"exit {done.returncode}: {done.stderr[:300]} {done.stderr[-300:]}")


def alone(binary):
    # Outside any sandbox a worker must refuse itself before it announces
    # readiness or reads input.
    done = subprocess.run([binary, "7"], cwd="/", env={}, input=b"x", capture_output=True, timeout=5)
    return done.returncode, done.stdout, done.stderr


def sign(path, identifier, entitlements):
    subprocess.run(["codesign", "--force", "--sign", "-", "--options", "runtime", "-i", identifier,
                    "--entitlements", entitlements, path], check=True, capture_output=True)
    shown = subprocess.run(["codesign", "-dvvv", path], check=True, capture_output=True, text=True)
    return next(line[7:] for line in shown.stderr.splitlines() if line.startswith("CDHash="))


def pin(bundle, key, value):
    subprocess.run(["plutil", "-replace", key, "-string", value, bundle / "Contents/Info.plist"], check=True)


def probe(root, port):
    """Run direct attempts from the worker's exact place, grants and parent."""
    copy = root / "Probe.app"
    shutil.copytree(app, copy, symlinks=True)
    source = root / "Values.swift"
    source.write_text(f'let probeRoot = "{root}"\nlet probePort: UInt16 = {port}\n'
                      'let probeHost = "local.browser-engine.localfile"\n')
    subprocess.run(["swiftc", "-swift-version", "5", "-target", "arm64-apple-macosx14.0", "-O",
                    "-module-cache-path", "target/swift-build-cache", "tests/macos/AccessChecks.swift",
                    "tests/local-file/native/probe/main.swift", source, "-o", copy / worker], check=True)
    # The same binary must succeed at everything when nothing confines it.
    if subprocess.run([copy / worker], cwd="/", env={}, timeout=5).returncode != 45:
        raise SystemExit("the unconfined control was refused")
    host, name = Path("crates/platform-macos"), "local.browser-engine.localfile"
    service = copy / "Contents/XPCServices/LocalPages.xpc"
    pin(service, "WorkerCDHash", sign(copy / worker, name + ".page", host / "Renderer/Launcher/Raster.entitlements"))
    pin(copy, "PagesCDHash", sign(service, name + ".pages", host / "Bundle/Browser.entitlements"))
    sign(copy, name, host / "LocalFile/Host.entitlements")
    run(copy, "--probe")
    print("The worker's place refused a sibling, a profile and loopback.")


with tempfile.TemporaryDirectory(dir="/private/tmp", prefix="be-host.") as name:
    root = Path(name)
    (root / "profile").mkdir()
    (root / "document").touch()
    (root / "profile/history").touch()
    (root / "page.html").write_text("<p>sibling</p>")
    with socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        listener.listen()
        port = listener.getsockname()[1]
        # Positive control. Each target works for this unsandboxed process.
        (root / "page.html").read_text()
        socket.create_connection(("127.0.0.1", port), 1).close()
        listener.accept()[0].close()
        run(app, str(root), str(port))
        probe(root, port)
        # The control connected once. The confined probe must add nothing.
        listener.accept()[0].close()
        listener.setblocking(False)
        try:
            listener.accept()
            raise SystemExit("a connection arrived")
        except BlockingIOError:
            pass
    shutil.rmtree(root / "Probe.app")
    (root / "Values.swift").unlink()
    if sorted(p.name for p in root.rglob("*")) != ["document", "history", "page.html", "profile"]:
        raise SystemExit("outside directory changed")

    # A validly signed but different worker must not start.
    changed = root / "Browser.app"
    shutil.copytree(app, changed, symlinks=True)
    shutil.copyfile("/usr/bin/true", changed / worker)
    subprocess.run(["codesign", "--force", "--sign", "-", changed / worker], check=True, capture_output=True)
    run(changed, "--off")
    # Seal the service again around that worker and pin the new service. The
    # host now accepts it, so only the service's own worker pin can refuse.
    host, name = Path("crates/platform-macos"), "local.browser-engine.localfile"
    service = changed / "Contents/XPCServices/LocalPages.xpc"
    sign(changed / worker, name + ".page", host / "Renderer/Launcher/Raster.entitlements")
    pin(changed, "PagesCDHash", sign(service, name + ".pages", host / "Bundle/Browser.entitlements"))
    sign(changed, name, host / "LocalFile/Host.entitlements")
    run(changed, "--refused")
    print("A changed worker was refused by the host, then by the service.")

with tempfile.TemporaryDirectory(dir=out) as name:
    # Never start the shipping worker without its sandbox. Its check would
    # then open the person's home folder. This build knows one empty folder.
    folder = Path(name) / "denial"
    folder.mkdir()
    bare = Path(name) / "worker"
    subprocess.run(["sh", "crates/script/reserve/build.sh", bare, "release", "denial-root-test"], check=True,
                   env={**os.environ, "LOCAL_PAGE_DENIAL_ROOT": str(folder)})
    if alone(bare) != (20, b"", b""):
        raise SystemExit("an unconfined worker did not refuse itself")
left = subprocess.run(["pgrep", "-fl", "MacOS/LocalPage"], capture_output=True, text=True).stdout
if left:
    raise SystemExit("a worker or service outlived its window")
print("Native package checks passed.")
