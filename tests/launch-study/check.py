"""Supply only synthetic, reachable controls for the local launcher build."""
import base64
import os
from pathlib import Path
import socket
import subprocess
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "rust"))
from project_rust import use_project_rust


def snapshot(root):
    # Access times can change on open. Contents and directory entries
    # must stay untouched throughout the control and sandboxed runs.
    entries = []
    for path in sorted(root.rglob("*")):
        st = path.lstat()
        entries.append((path, st.st_size, st.st_ino, st.st_mtime_ns))
    return entries


def run_study(env):
    # Accept only the two test-authored PNGs. Neither a page nor an XPC
    # reply may choose a destination. Keep captures out of the timing CSV.
    remaining = {}
    if sys.argv[1:] == ["--page"]:
        remaining = {b"capture-top": "page-top.png", b"capture-end": "page-end.png"}
    needs_pressure = sys.argv[1:] == ["--pressure"]
    needs_recovery = bool(remaining)
    command = ["sh", "tests/launch-study/run.sh", *sys.argv[1:]]
    with subprocess.Popen(command, env=env, stdout=subprocess.PIPE) as process:
        for line in iter(lambda: process.stdout.readline(12 << 20), b""):
            if not line.endswith(b"\n"):
                raise SystemExit("Invalid launcher output length")
            if line == b"page-pressure-passed\n":
                if not needs_pressure:
                    raise SystemExit("Unexpected pressure result")
                needs_pressure = False
            # Only the serial combined client runs the signed tab checks. Require
            # exactly one completion after both losses and manual reloads.
            if line == b"tab-recovery-passed\n":
                if not needs_recovery:
                    raise SystemExit("Unexpected recovery result")
                needs_recovery = False
                continue
            if not line.startswith(b"capture-"):
                sys.stdout.buffer.write(line)
                continue
            name, payload = line[:-1].split(b" ", 1)
            if name not in remaining:
                raise SystemExit("Unexpected capture")
            png = base64.b64decode(payload, validate=True)
            if not png.startswith(b"\x89PNG\r\n\x1a\n") or len(png) > 8 << 20:
                raise SystemExit("Invalid capture")
            (Path("target") / remaining.pop(name)).write_bytes(png)
    if process.returncode or remaining:
        raise SystemExit("Incomplete launcher run")
    if needs_pressure:
        raise SystemExit("Missing paired page results")
    if needs_recovery:
        raise SystemExit("Missing signed tab recovery")


if sys.argv[1:] not in ([], ["--page"], ["--pressure"]):
    raise SystemExit("Expected no argument, --page or --pressure")
use_project_rust()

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
        if sys.argv[1:]:
            subprocess.run(["sh", "tests/broker-study/child.sh"], env=env, check=True)
            listener.accept()[0].close()
        run_study(env)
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
