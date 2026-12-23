"""Ad hoc by default. Development signing is an explicit local option. Run from the repository root."""
import os
from pathlib import Path
import socket
import subprocess
import sys
import tempfile

from controls import quiet, snapshot


def check(root, signed):
    # Require an exclusively owned, physical fixture directory. No open
    # accepts an existing document, profile directory or history record.
    if (root.parent != Path("/private/tmp") or not root.name.startswith("be-host.")
            or root.resolve() != root or root.stat().st_uid != os.getuid()
            or root.stat().st_mode & 0o077):
        raise ValueError("Expected a private fixture directory")
    (root / "profile").mkdir()
    (root / "document").touch(exist_ok=False)
    (root / "profile/history").touch(exist_ok=False)
    original = snapshot(root)
    target = Path("target").resolve()
    target.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=target, prefix="access.") as directory, socket.socket() as listener:
        work = Path(directory)
        listener.bind(("127.0.0.1", 0))
        listener.listen()
        listener.settimeout(2)
        port = str(listener.getsockname()[1])
        env = dict(os.environ, STUDY_ROOT=str(root), STUDY_PORT=port)
        build = ["sh", "tests/composition/access/build.sh", work]
        identifier = "local.browser-engine.rust"
        if signed:
            build.append("--signed-bound")
            identifier += ".signedpages"
        subprocess.run(build, env=env, check=True)
        selection = (work / "selection").read_bytes()
        (work / "selection").unlink()

        def positive():
            for command in ([work / "swift-control", root, port],
                            [work / "rust-control", "--positive-control"]):
                quiet(listener)
                subprocess.run(command, env={}, cwd="/", check=True, timeout=5)
                listener.accept()[0].close()
                quiet(listener)

        # Keep the same listener alive throughout. A refusal from a dead
        # endpoint or a control using an old compiled port cannot qualify.
        positive()
        subprocess.run([sys.executable, "-B", "tests/composition/verify.py", work / "Browser.app",
                        identifier, "--access"], env=env, input=selection, check=True)
        quiet(listener)
        positive()
        if original != snapshot(root):
            raise ValueError("Synthetic files changed")
        print("Five instrumented roles denied all six operations. Both controls passed before and after.")


if __name__ == "__main__":
    if sys.argv[1:] not in ([], ["--signed-bound"]) or sys.platform != "darwin":
        raise SystemExit("Use no arguments or --signed-bound on Apple Silicon macOS")
    with tempfile.TemporaryDirectory(dir="/private/tmp", prefix="be-host.composition.") as directory:
        check(Path(directory), sys.argv[1:] == ["--signed-bound"])
