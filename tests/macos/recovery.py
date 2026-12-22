"""Drive fixed, independently sandboxed fixture lifetimes for the signed host."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import os
import subprocess

helper = Path("target/RecoveryFixture.app/Contents/MacOS/RecoveryFixture").resolve()


def supervise(commands, events):
    # The host owns the schedule. Only this driver can start a process.
    # Pass one private pipe pair serially, never a path or a profile descriptor.
    with commands, events:
        for index, mode in enumerate((b"L", b"I", b"I", b"L"), start=1):
            if commands.read(1) != mode:
                raise SystemExit(f"Missing fixture launch or wrong phase at step {index}")
            # One disposable helper consumes only the release byte. The host
            # receives the exit event only after the driver reaps this child.
            result = subprocess.run(
                [helper, mode], stdin=commands, stdout=events, stderr=subprocess.DEVNULL,
                env={}, cwd="/", timeout=5,
            )
            if result.returncode != 79:
                raise SystemExit(f"Unexpected fixture exit {result.returncode}")
            events.write(b"E")


def pipe():
    read, write = os.pipe()
    return os.fdopen(read, "rb", 0), os.fdopen(write, "wb", 0)


def run_with_helpers(command):
    commands, sender = pipe()
    receiver, events = pipe()
    # Close the host ends before joining the driver on every exit, including
    # a failed handshake. A dead host cannot leave an unbounded reader behind.
    with ThreadPoolExecutor(max_workers=1) as executor:
        running = executor.submit(supervise, commands, events)
        with sender, receiver:
            descriptor = sender.fileno()
            result = subprocess.run(
                command, cwd="/", env={"BE_FIXTURE_PIPE": str(descriptor)},
                stdin=receiver, pass_fds=(descriptor,), capture_output=True, timeout=150,
            )
        # Preserve the signed host's own error when it exits before the
        # next helper. The caller still requires both outcomes to pass.
        return result, running.exception()
