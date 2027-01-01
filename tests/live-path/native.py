"""Drive the packaged trial app offscreen, in all three offline variants.

usage: native.py [--signed] [--built] or native.py --signed --inventory
Every part runs under App Sandbox with fixed bundle names and synthetic data.
No build here holds a network permission, and none names a real host.
"""
import base64
import json
import os
import re
from pathlib import Path
import socket
import subprocess
import sys
import tempfile

import inspect_bundle

OPTIONS = sys.argv[1:]
INVENTORY = OPTIONS == ["--signed", "--inventory"]
if not INVENTORY and not set(OPTIONS) <= {"--signed", "--built"}:
    raise SystemExit(2)
SIGNED = ["--signed"] if "--signed" in OPTIONS else []
OUT = Path("target/live-path")


def build(child, **extra):
    if "--built" in OPTIONS and child != "access":
        return
    subprocess.run(["sh", "crates/platform-macos/LivePath/build.sh", child, "--checks", *SIGNED],
                   check=True, env={**os.environ, **extra})


def place(child, option=""):
    scripts = "-scripts" if option == "--scripts" else ""
    return OUT / (child + "-checks" + scripts + ("-signed" if SIGNED else "")) / "Browser.app"


def run(child, option, seconds):
    app = place(child, option).resolve()
    done = subprocess.run([app / "Contents/MacOS/Browser", option], cwd="/", env={}, timeout=seconds,
                          stdin=subprocess.DEVNULL, capture_output=True, text=True)
    pictures = OUT / "pictures"
    pictures.mkdir(exist_ok=True)
    for line in done.stdout.splitlines():
        if line.startswith("capture "):
            _, name, data = line.split(" ")
            (pictures / (name + ".png")).write_bytes(base64.b64decode(data))
        else:
            print(line)
    # Only the two controlled exits may leave without the normal success
    # message. Require both the exact phase marker and process status.
    exits = {"--leave-idle": (73, "Leaving with an idle page\n"),
             "--leave-held": (74, "Leaving during a held load\n")}
    if option in exits:
        if (done.returncode, done.stdout) != exits[option]:
            raise SystemExit(f"Unexpected exit for {option}: {done.returncode}")
    elif done.returncode or "Live path checks passed." not in done.stdout:
        raise SystemExit(f"{child} {option} ended with {done.returncode}\n{done.stderr[-2000:]}")
    # Only this app's own programs count. Services leave with their caller.
    for _ in range(50):
        left = subprocess.run(["pgrep", "-f", re.escape(str(app)) + "/"], capture_output=True)
        if left.returncode == 1 and not left.stdout and not left.stderr:
            return
        if left.returncode != 0:
            raise SystemExit("Could not check service retirement")
        subprocess.run(["sleep", "0.1"], check=True)
    raise SystemExit("a service or worker outlived the app")


def restart():
    app = place("replies").resolve()
    identifier = "local.browser-engine.livepath" + (".signed" if SIGNED else "")

    def checked():
        subprocess.run(["codesign", "--verify", "--deep", "--strict", app], check=True)
        return inspect_bundle.inspect(app, identifier, "replies", False)

    # A rebuilt or spare launcher would not prove recovery on this identity.
    original = checked()
    for option in ("--lose", "--leave-idle", "--leave-held", "--recover"):
        run("replies", option, 60)
        if checked() != original:
            raise SystemExit("Signed app changed during restart")
    print("Same app and service pins through all four launches")


def access():
    # The probe reaches these targets without a sandbox, or it proves nothing.
    with tempfile.TemporaryDirectory(dir="/private/tmp", prefix="be-host.") as name:
        root = Path(name)
        (root / "profile").mkdir()
        (root / "document").touch()
        (root / "profile/history").touch()
        with socket.socket() as listener:
            listener.bind(("127.0.0.1", 0))
            listener.listen()
            build("access", STUDY_ROOT=str(root), STUDY_PORT=str(listener.getsockname()[1]))
            # The unsandboxed control connected once while it was built.
            listener.settimeout(5)
            listener.accept()[0].close()
            run("access", "--access", 60)
            listener.setblocking(False)
            try:
                listener.accept()
            except BlockingIOError:
                return
            raise SystemExit("a connection arrived from the sandbox")


if INVENTORY:
    # Never attribute a prebuilt executable to the current checkout.
    import inventory
    tree = inventory.artifacts.source()
for variant in ("replies", "sockets"):
    build(variant)
if INVENTORY:
    before = inventory.capture(tree)
# Each part starts its own app, so none inherits another's services.
for part in ("--pages", "--pan", "--search", "--refusals", "--limits", "--stops", "--records", "--release", "--control"):
    run("replies", part, 120)
restart()
# Reuse the fixed offline identity only after the ordinary checks finish.
# Always rebuild this control, even when testing existing ordinary packages.
subprocess.run(["sh", "crates/platform-macos/LivePath/build.sh", "replies", "--checks", *SIGNED],
               check=True, env={**os.environ, "SINGLE_PAGE_CHECKS": "1"})
for part in ("--single-error", "--single-ok", "--single-stop"):
    run("single", part, 60)
run("sockets", "--sockets", 60)
# The same app with its script worker. Its replies are compiled too.
subprocess.run(["sh", "crates/platform-macos/LivePath/build.sh", "replies", "--checks", "--scripts", *SIGNED],
               check=True)
run("replies", "--scripts", 60)
if INVENTORY:
    inventory.same(before, inventory.capture(tree))
access()
if INVENTORY:
    print("OFFLINE INVENTORY " + json.dumps(before, sort_keys=True))
print("Native live path checks passed.")
