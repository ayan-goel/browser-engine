"""Bounded one-child exchange for compiled synthetic cases."""
from dataclasses import dataclass
import os
import selectors
import signal
import struct
import subprocess
import time

HEADER = struct.Struct("<4sQQQIHHBBH")
# Permit launch and reap around the worker's independent two-second watch.
DEADLINE = 5


class CheckError(Exception):
    pass


@dataclass(frozen=True)
class Binding:
    generation: int
    length: int
    blocks: int
    width = 120
    height = 80
    scale = 1
    size = width * height * 4

    def arguments(self):
        return [str(n) for n in (1, self.generation, self.width, self.height,
                                 self.scale, self.blocks, self.length)]

    def header(self, tag, size):
        return HEADER.pack(tag, 1, self.generation, 1, size, self.width, self.height,
                           self.scale, self.blocks, 0)

    def ready(self):
        return self.header(b"BJR1", self.length)

    def opening(self):
        return self.header(b"BJO1", self.length)

    def frame(self):
        return self.header(b"BJF1", self.size)


def expect(actual, expected):
    # A bad worker can put arbitrary bytes in place of a status or header.
    # Never include them in diagnostics.
    if actual != expected:
        raise CheckError("header mismatch")


def read(stream, count, deadline):
    data = bytearray()
    with selectors.DefaultSelector() as events:
        events.register(stream, selectors.EVENT_READ)
        while len(data) < count:
            remaining = deadline - time.monotonic()
            if remaining <= 0 or not events.select(remaining):
                raise TimeoutError("worker output")
            chunk = os.read(stream.fileno(), count - len(data))
            if not chunk:
                raise EOFError
            data.extend(chunk)
    return bytes(data)


def exchange(binary, verifier, generation, html, blocks=0, *, status=0, change=None,
             cancel=False, requirement="match", disconnect=False):
    body = html.encode("utf-8")
    binding = Binding(generation, len(body), blocks)
    deadline = time.monotonic() + DEADLINE
    child = subprocess.Popen(
        [binary, *binding.arguments()], cwd="/", env={}, close_fds=True,
        stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, bufsize=0,
    )
    pixels = None
    try:
        expect(read(child.stdout, HEADER.size, deadline), binding.ready())
        # INVARIANT: this owner has not waited on the worker. Its number
        # stays reserved until the independent check has finished.
        result = subprocess.run(
            [verifier, str(child.pid), requirement], cwd="/", env={}, close_fds=True,
            stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
            timeout=max(0, deadline - time.monotonic()),
        )
        if time.monotonic() >= deadline:
            raise TimeoutError("identity check")
        if requirement in ("wrong-role", "wrong-hash"):
            if result.returncode != 42:
                raise CheckError("expected a requirement mismatch")
            # EOF without an opening must produce a silent wire refusal.
            child.stdin.close()
            status = 18
        elif requirement != "match" or result.returncode != 0:
            raise CheckError("live worker identity")
        elif disconnect:
            # Keep the writer open and send no request. Only the worker's
            # independent watch can observe that its reply reader left.
            child.stdout.close()
            status = 19
        elif cancel:
            # Withhold the opening so there can be no race with a valid frame.
            child.kill()
            status = -signal.SIGKILL
        else:
            message = binding.opening() + body
            if change is not None:
                message = change(message)
            # All study pages fit one atomic pipe write, even on a platform
            # with the minimum POSIX PIPE_BUF. Never block on a second write.
            if len(message) > 512 or os.write(child.stdin.fileno(), message) != len(message):
                raise CheckError("fixture write")
            child.stdin.close()
            if status == 0:
                expect(read(child.stdout, HEADER.size, deadline), binding.frame())
                pixels = read(child.stdout, binding.size, deadline)
        if child.wait(timeout=max(0, deadline - time.monotonic())) != status:
            raise CheckError("unexpected worker exit")
        # A private reply cannot be complete until every writer has closed.
        for stream in (child.stdout, child.stderr):
            if stream is child.stdout and disconnect:
                continue
            try:
                read(stream, 1, deadline)
            except EOFError:
                continue
            raise CheckError("surplus worker output")
        return pixels
    finally:
        if child.poll() is None:
            child.kill()
        child.wait()
        for stream in (child.stdin, child.stdout, child.stderr):
            stream.close()
