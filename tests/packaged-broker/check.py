"""Offscreen, ad hoc signed checks. The listener and files exist only for these controls."""
from pathlib import Path
import os
import plistlib
import select
import shutil
import socket
import subprocess
import sys
import tempfile
import time
import uuid

work = Path(sys.argv[1])
template = work / "Browser.app"
sandbox = "crates/platform-macos/Bundle/Browser.entitlements"
host = "local.browser-engine.rust"
wrong = "0" * 40


def run(*args, **options):
    return subprocess.run(args, check=True, timeout=90, **options)


def replace(bundle, key, value):
    run("plutil", "-replace", key, "-string", value, bundle / "Contents/Info.plist")


def sign(bundle, identifier):
    run("codesign", "--force", "--sign", "-", "--options", "runtime",
        "-i", identifier, "--entitlements", sandbox, bundle)


def check_rights(path, child=False):
    signed = run("codesign", "-d", "--entitlements", "-", "--xml", path, stdout=subprocess.PIPE)
    expected = {"com.apple.security.app-sandbox": True}
    if child:
        expected["com.apple.security.inherit"] = True
    rights = plistlib.loads(signed.stdout)
    if rights != expected or not all(value is True for value in rights.values()):
        raise RuntimeError("unexpected entitlements")


def variant(mode):
    app = work / mode / "Browser.app"
    shutil.copytree(template, app)
    service = app / "Contents/XPCServices/Broker.xpc"
    if mode == "client":
        replace(app, "StudyBuild", str(uuid.uuid4()).upper())
    if mode == "service":
        replace(app, "BrokerCDHash", wrong)
    if mode == "tool":
        replace(service, "NestedCDHash", wrong)
        sign(service, host + ".broker")
        info = run("codesign", "-dvvv", service, stderr=subprocess.PIPE).stderr.decode()
        digest = next(line[7:] for line in info.splitlines() if line.startswith("CDHash="))
        replace(app, "BrokerCDHash", digest)
    sign(app, host)
    run("codesign", "--verify", "--deep", "--strict", app)
    check_rights(app)
    check_rights(service)
    check_rights(service / "Contents/MacOS/Controlled", child=True)
    return app / "Contents/MacOS/Browser"


def abrupt(binary):
    # The child stalls for five seconds. Require it gone in two, before its
    # own fallback can cause a false pass. No signal is sent to a PID.
    with subprocess.Popen([binary, "loss"], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          text=True) as process:
        if not select.select([process.stdout], [], [], 10)[0]:
            process.stdin.close()
            raise RuntimeError("missing partial reply")
        fields = process.stdout.readline().split()
        if len(fields) != 2 or fields[0] != "held" or not fields[1].isdigit():
            raise RuntimeError("missing service")
        try:
            children = run("pgrep", "-P", fields[1], "-x", "Controlled", stdout=subprocess.PIPE)
            child, = children.stdout.split()
        except Exception:
            process.stdin.close()
            raise
        start = time.monotonic()
        process.communicate("exit\n", timeout=2)
        if process.returncode:
            raise RuntimeError("caller failed before abrupt loss")
        while time.monotonic() - start < 2:
            try:
                os.kill(int(child), 0)
            except ProcessLookupError:
                print("Partial-reply child gone after abrupt caller loss")
                return
            time.sleep(0.02)
        raise RuntimeError("child survived caller loss")


def snapshot(root):
    return [(p, p.stat().st_size, p.stat().st_mtime_ns) for p in sorted(root.rglob("*"))]


with tempfile.TemporaryDirectory(dir="/private/tmp", prefix="be-host.packaged-broker.") as directory:
    root = Path(directory)
    (root / "profile").mkdir()
    for name in ("document", "profile/history"):
        (root / name).touch()
    before = snapshot(root)
    with socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        listener.listen()
        listener.settimeout(2)
        port = str(listener.getsockname()[1])
        run(work / "control", root, port)
        listener.accept()[0].close()
        build = str(uuid.uuid4()).upper()
        replace(template, "StudyBuild", build)
        env = dict(os.environ, STUDY_ROOT=directory, STUDY_PORT=port)
        run("sh", "crates/platform-macos/Broker/package.sh", template, build, "--checks", env=env)
        listener.accept()[0].close()
        for mode in ("normal", "client", "service", "tool"):
            run(variant(mode), mode)
        abrupt(variant("loss"))
        if select.select([listener], [], [], 0)[0] or snapshot(root) != before:
            raise RuntimeError("unexpected connection or file change")
        print("Service and child access denials passed")
