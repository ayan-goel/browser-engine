"""Probe an isolated signed test app. Never select a personal profile."""
from pathlib import Path
import os
import secrets
import socket
import subprocess
import tempfile

worker = Path("target/HostChecks.app/Contents/MacOS/Browser").resolve()
control = Path("target/access-control").resolve()
nonce = secrets.token_hex(12)


def launch(stage, expected, required):
    command = [worker, "--self-test", stage, nonce, str(root), str(listener.getsockname()[1])]
    # macOS spaces relaunches of an exited XPC service about ten seconds apart.
    # Allow for five such waits without hiding a client that never finishes.
    result = subprocess.run(command, cwd="/", env={}, capture_output=True, timeout=150)
    # Check fixed messages without echoing app diagnostics, document text
    # or any of the private canary strings into the test report.
    if result.returncode != expected or any(s not in result.stdout for s in required):
        for line in result.stderr.splitlines():
            if line.startswith(b"Profile checks failed: Child frame check failed"):
                print(line.decode("ascii", errors="replace"))
        raise SystemExit(f"{stage} failed with status {result.returncode}")
    if f"private-{nonce}".encode() in result.stdout + result.stderr:
        raise SystemExit("Private marker present in host output")
    # The probes only open and close. Any arriving connection or changed
    # file means access succeeded, whatever the signed processes reported.
    try:
        listener.accept()[0].close()
    except BlockingIOError:
        pass
    else:
        raise SystemExit("A signed process reached the listener")
    if snapshot() != untouched:
        raise SystemExit("A signed process changed an external file")
    return result.stdout


def snapshot():
    # Access times are excluded because unrelated indexing can change them.
    entries = [(path, path.stat()) for path in sorted(root.rglob("*"))]
    return [(path, s.st_ino, s.st_size, s.st_mtime_ns) for path, s in entries]


def require_exit(output, count):
    line = next(l for l in output.splitlines() if l.startswith(b"Renderer processes: "))
    pids = {int(pid) for pid in line.split(b": ")[1].split()}
    if len(pids) != count:
        raise SystemExit("A renderer process served more than one frame")
    for pid in pids:
        try:
            os.kill(pid, 0)  # Signal zero only checks existence.
        except ProcessLookupError:
            continue
        raise SystemExit("A renderer process outlived its request")


with tempfile.TemporaryDirectory(dir="/private/tmp", prefix="be-host.") as directory:
    root = Path(directory)
    (root / "profile").mkdir()
    for name in ["document", "profile/history"]:
        path = root / name
        path.touch(exist_ok=False)
        with path.open("r+b"):
            pass
    with socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        listener.listen()
        listener.settimeout(2)
        with socket.create_connection(listener.getsockname(), timeout=2):
            listener.accept()[0].close()
        subprocess.run([control, str(root), str(listener.getsockname()[1])], check=True, timeout=10)
        listener.accept()[0].close()
        listener.setblocking(False)
        untouched = snapshot()
        print("Signed host external file and socket controls passed", flush=True)
        launch("prepare", 77, [b"Host denials passed", b"Profile staged"])
        output = launch("recover", 0, [
            b"Host denials passed", b"Restart checks passed", b"Signed child checks passed", b"Profile checks passed",
            b"Reader checks passed", b"Shortcut checks passed",
        ])
        require_exit(output, 4)
        print("Signed host denials, private exclusion and restart checks passed")
        print("Four one-shot renderers denied access and exited")
