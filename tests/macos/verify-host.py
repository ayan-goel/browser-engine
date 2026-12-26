"""Probe an isolated signed test app. Never select a personal profile."""
from pathlib import Path
import os
import re
import secrets
import socket
import subprocess
import tempfile

from recovery import run_with_helpers

worker = Path("target/HostChecks.app/Contents/MacOS/Browser").resolve()
control = Path("target/access-control").resolve()
nonce = secrets.token_hex(12)


def launch_error(result, expected, required):
    # Inspect both streams before reporting even a known source location.
    # An unexpected exit must never turn a privacy failure into a log entry.
    if f"private-{nonce}".encode() in result.stdout + result.stderr:
        return "Private marker present in host output"
    if result.returncode != expected or any(s not in result.stdout for s in required):
        for line in result.stderr.splitlines():
            # The signed host can name a test assertion, never a path,
            # runtime message or profile value. Rebuild the line from a
            # known source name and line number instead of echoing stderr.
            match = re.fullmatch(
                rb"(Profile|Reader) checks failed: Fixture check ([A-Za-z0-9_]{1,80}[.]swift):([1-9][0-9]{0,3})",
                line,
            )
            if match:
                stage, name, number = (part.decode("ascii") for part in match.groups())
                for folder in ("tests/macos", "crates/platform-macos"):
                    source = Path(folder) / name
                    if source.is_file() and int(number) <= len(source.read_bytes().splitlines()):
                        return f"{stage} checks failed: Fixture check {name}:{number}"
        return f"failed with status {result.returncode}"
    return None


def check_stage(stage, result, expected, required, helper_error):
    error = launch_error(result, expected, required)
    if error:
        raise SystemExit(f"{stage} {error}")
    if helper_error is not None:
        raise helper_error


def check_diagnostics():
    # A failed child used to print this line before scanning for the marker.
    line = f"Profile checks failed: Child frame check failed private-{nonce}".encode()
    failed = subprocess.CompletedProcess([], 1, b"", line)
    if launch_error(failed, 0, []) != "Private marker present in host output":
        raise SystemExit("Private diagnostic control failed")
    site = b"Profile checks failed: Fixture check HostChecks.swift:23"
    for diagnostic, expected in [
        (site, site.decode("ascii")),
        (site.replace(b":23", b":9999"), "failed with status 1"),
        (site.replace(b"HostChecks", b"X" * 300), "failed with status 1"),
        (site + b" unexpected data", "failed with status 1"),
        (site.replace(b"HostChecks", b"../HostChecks"), "failed with status 1"),
        (site.replace(b"HostChecks", b"UnknownFile"), "failed with status 1"),
        (b"Profile checks failed: Child frame check failed with extra text", "failed with status 1"),
    ]:
        sample = subprocess.CompletedProcess([], 1, b"", diagnostic)
        if launch_error(sample, 0, []) != expected:
            raise SystemExit("Unexpected source location diagnostic")
    # A private marker overrides even a valid location on the other stream.
    private = subprocess.CompletedProcess([], 1, line, site)
    if launch_error(private, 0, []) != "Private marker present in host output":
        raise SystemExit("Source diagnostic hid a private marker")
    # A failed host must explain an early EOF, but a successful host must
    # never hide a missing launch or an unexpected fixture exit.
    missing = SystemExit("Missing helper")
    for result, message in [
        (failed, "prepare Private marker present in host output"),
        (subprocess.CompletedProcess([], 76, b"", b""), "Missing helper"),
    ]:
        try:
            check_stage("prepare", result, 76, [], missing)
        except SystemExit as error:
            if str(error) == message:
                continue
        raise SystemExit("Unexpected recovery diagnostic")


def launch(stage, expected, required):
    command = [worker, "--self-test", stage, nonce, str(root), str(listener.getsockname()[1])]
    # macOS spaces relaunches of an exited XPC service about ten seconds apart.
    # Allow for five such waits without hiding a client that never finishes.
    helper_error = None
    if stage == "prepare":
        result, helper_error = run_with_helpers(command)
    else:
        result = subprocess.run(command, cwd="/", env={}, capture_output=True, timeout=150)
    check_stage(stage, result, expected, required, helper_error)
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


check_diagnostics()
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
        launch("prepare", 76, [
            b"Host denials passed", b"Private isolation and save passed", b"Fixture exits passed",
        ])
        launch("review", 77, [
            b"Host denials passed", b"Lazy selection and queued clear passed", b"No automatic restore passed",
        ])
        output = launch("recover", 0, [
            b"Host denials passed", b"Restart checks passed", b"Invalid profiles preserved",
            b"Signed child checks passed", b"Profile checks passed",
            b"Reader checks passed", b"Shortcut checks passed",
        ])
        require_exit(output, 4)
        print("Signed host denials, private exclusion and restart checks passed")
        print("Three launches verified lazy selection, queued clear, staging and invalid records")
        print("Fixture exits, cancellation, manual recovery and unclean restart passed")
        print("Four one-shot renderers denied access and exited")
