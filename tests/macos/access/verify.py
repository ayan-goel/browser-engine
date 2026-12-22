"""Check denials inside the unmodified, signed Browser.app."""
import errno
import os
from pathlib import Path
import socket
import subprocess
import tempfile

app = Path("target/Browser.app").resolve()
binary = app / "Contents/MacOS/Browser"
library = Path("target/access/injected.dylib").resolve()
control = Path("target/access-control").resolve()
IDENTITY = "local.browser-engine.rust"


def signature():
    subprocess.run(["codesign", "--verify", "--strict", app], check=True)
    details = subprocess.run(["codesign", "-dvvv", app], check=True, capture_output=True, text=True).stderr
    return next(line for line in details.splitlines() if line.startswith("CDHash="))


def run(command, root, port):
    read, write = os.pipe()
    process = subprocess.Popen(
        command, cwd="/", stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
        preexec_fn=lambda: os.dup2(write, 3), pass_fds=(3,),
        env={"DYLD_INSERT_LIBRARIES": str(library), "BE_ACCESS_ROOT": str(root), "BE_ACCESS_PORT": str(port)})
    os.close(write)
    try:
        output, errors = process.communicate(timeout=150)
    except subprocess.TimeoutExpired:
        process.kill()
        process.wait()
        raise SystemExit("access run timed out") from None
    with os.fdopen(read, "rb") as stream:
        lines = stream.read().decode("ascii").splitlines()
    if process.returncode:
        # Test-authored diagnostics only. They name a check, never a path.
        reason = [line for line in errors.decode(errors="replace").splitlines() if "checks failed" in line]
        raise SystemExit(f"access run exited {process.returncode}: {reason[:1]}")
    records = [(phase, identity, [int(n) for n in numbers.split(",")])
               for phase, identity, numbers in (line.split(" ") for line in lines)]
    if [record[0] for record in records] != ["start", "finish"] or any(len(r[2]) != 6 for r in records):
        raise SystemExit("access report is incomplete")
    return records, output


def snapshot(root):
    entries = [(path, path.stat()) for path in sorted(root.rglob("*"))]
    return [(path, s.st_ino, s.st_size, s.st_mtime_ns) for path, s in entries]


before = signature()
exports = subprocess.run(["nm", "-gU", binary], check=True, capture_output=True, text=True).stdout
if "access_begin" in exports:
    raise SystemExit("The app contains the probe")
with tempfile.TemporaryDirectory(dir="/private/tmp", prefix="be-host.") as directory:
    root = Path(directory)
    (root / "profile").mkdir()
    for name in ("document", "profile/history"):
        (root / name).touch(exist_ok=False)
    with socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        listener.listen()
        port = listener.getsockname()[1]
        # The same library, files and port must work without the sandbox.
        records, _ = run([control, str(root), str(port)], root, port)
        if any(any(numbers) for _, _, numbers in records):
            raise SystemExit("unsandboxed control was refused")
        listener.settimeout(2)
        for _ in range(3):
            listener.accept()[0].close()
        listener.setblocking(False)
        untouched = snapshot(root)
        records, output = run([binary, "--self-test"], root, port)
        for phase, identity, numbers in records:
            if identity != IDENTITY or any(n not in (errno.EPERM, errno.EACCES) for n in numbers):
                raise SystemExit(f"{phase}: {identity} returned {numbers}")
            print(f"{phase}: six operations refused with {sorted(set(numbers))}")
        for line in (b"Focus checks passed.", b"Library controls passed.", b"Profile checks passed."):
            if line not in output:
                raise SystemExit(f"self-test did not reach {line.decode()}")
        try:
            listener.accept()
        except BlockingIOError:
            pass
        else:
            raise SystemExit("Browser.app reached the listener")
        if snapshot(root) != untouched:
            raise SystemExit("Browser.app changed an external file")
if signature() != before:
    raise SystemExit("Browser.app changed during the run")
print("Browser.app denials passed on the shipped binary with working controls")
