"""Supply only synthetic, reachable controls for the local launcher build."""
import os
from pathlib import Path
import socket
import subprocess
import sys
import tempfile


def snapshot(root):
    # Access times can change on open. Contents and directory entries
    # must stay untouched throughout the control and sandboxed runs.
    entries = []
    for path in sorted(root.rglob("*")):
        st = path.lstat()
        entries.append((path, st.st_size, st.st_ino, st.st_mtime_ns))
    return entries


if sys.argv[1:] not in ([], ["--page"]):
    raise SystemExit("Expected no argument or --page")

with tempfile.TemporaryDirectory(dir="/private/tmp", prefix="be-host.") as directory:
    root = Path(directory)
    (root / "profile").mkdir()
    for name in ("document", "profile/history"):
        (root / name).touch(exist_ok=False)
    original = snapshot(root)
    with socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        listener.listen()
        listener.settimeout(2)
        port = str(listener.getsockname()[1])
        # Only the build supplies these values. Neither the client packet
        # nor the child's empty environment can choose the probe endpoints.
        env = dict(os.environ, STUDY_ROOT=directory, STUDY_PORT=port)
        out = Path("target/launch-control")
        subprocess.run(["rustc", "--edition=2024", "-Dwarnings", "-O",
                        "tests/launch-study/control.rs", "-o", out], env=env, check=True)
        subprocess.run([out], check=True, timeout=5)
        listener.accept()[0].close()
        swift = Path("target/launch-service-control")
        subprocess.run(["swiftc", "-swift-version", "5", "-warnings-as-errors", "-O",
                        "tests/macos/AccessChecks.swift", "tests/macos/control/main.swift",
                        "-o", swift], check=True)
        subprocess.run([swift, root, port], stdout=sys.stderr, check=True, timeout=5)
        listener.accept()[0].close()
        subprocess.run(["sh", "tests/launch-study/run.sh", *sys.argv[1:]], env=env, check=True)
        listener.setblocking(False)
        try:
            listener.accept()[0].close()
        except BlockingIOError:
            pass
        else:
            raise SystemExit("Unexpected launcher connection")
    if snapshot(root) != original:
        raise SystemExit("External test files changed")
    print("Launcher and renderer external access checks passed", file=sys.stderr)
