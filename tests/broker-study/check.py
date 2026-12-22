"""Keep external controls live through signing and the broker XPC checks."""
from pathlib import Path
import os
import shutil
import socket
import subprocess
import sys
import tempfile


def snapshot(root):
    # The fixtures start empty. Ignore access times from the positive control.
    entries = []
    for path in sorted(root.rglob("*")):
        st = path.lstat()
        entries.append((path, st.st_size, st.st_ino, st.st_mtime_ns))
    return entries


work = Path(sys.argv[1])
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
        # A missing file or unreachable listener cannot count as a denial.
        # The unsigned control must complete all six operations first.
        subprocess.run([work / "control", root, port], check=True, timeout=5)
        listener.accept()[0].close()
        env = dict(os.environ, STUDY_ROOT=directory, STUDY_PORT=port)
        subprocess.run(["sh", "tests/broker-study/child.sh"], env=env, check=True)
        listener.accept()[0].close()
        service = work / "Host.app/Contents/XPCServices/Broker.xpc"
        shutil.copy("target/release/examples/checked-broker", service / "Contents/MacOS/Controlled")
        subprocess.run(["sh", "tests/broker-study/sign.sh", work, root, port], check=True)
        listener.setblocking(False)
        try:
            listener.accept()[0].close()
        except BlockingIOError:
            pass
        else:
            raise SystemExit("Unexpected broker connection")
    if snapshot(root) != original:
        raise SystemExit("External test files changed")
    print("Broker service and child external access checks passed")
