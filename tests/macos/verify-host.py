"""Probe an isolated signed test app. Never select a personal profile."""
from pathlib import Path
import secrets
import socket
import subprocess
import tempfile

worker = Path("target/HostChecks.app/Contents/MacOS/Browser").resolve()
nonce = secrets.token_hex(12)


def launch(stage, expected, required):
    command = [worker, "--self-test", stage, nonce, str(root), str(listener.getsockname()[1])]
    result = subprocess.run(command, cwd="/", env={}, capture_output=True, timeout=60)
    # Check fixed messages without echoing app diagnostics, document text
    # or any of the private canary strings into the test report.
    if result.returncode != expected or any(s not in result.stdout for s in required):
        for line in result.stderr.splitlines():
            if line.startswith(b"Profile checks failed: Child frame check failed"):
                print(line.decode("ascii", errors="replace"))
        raise SystemExit(f"{stage} failed with status {result.returncode}")
    if f"private-{nonce}".encode() in result.stdout + result.stderr:
        raise SystemExit("Private marker present in host output")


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
        print("Signed host external file and socket controls passed", flush=True)
        launch("prepare", 77, [b"Host denials passed", b"Profile staged"])
        launch("recover", 0, [
            b"Host denials passed", b"Restart checks passed", b"Signed child checks passed", b"Profile checks passed",
            b"Reader checks passed", b"Shortcut checks passed",
        ])
        print("Signed host denials, private exclusion and restart checks passed")
