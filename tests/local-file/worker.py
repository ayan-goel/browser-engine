"""Own one page worker and both of its pipes for a single test run."""
import os
import selectors
import signal
import struct
import subprocess
import time

REQUEST = struct.Struct("<4sIIBBHIHHIHHII")
REPLY = struct.Struct("<4sIIBBHIHHII")
OPEN, VIEW, CLICK, TYPE, ERASE, TURN = range(1, 7)
NEVER = 0xFFFFFFFF
# The worker allows two seconds. Leave the same margin as the native host.
DEADLINE = 3


class Reply:
    def __init__(self, header, pixels):
        (self.magic, self.document, self.operation, self.flags, self.zero, self.errors,
         self.length, self.width, self.height, self.content, self.wait) = REPLY.unpack(header)
        self.pixels = pixels
        self.editing = bool(self.flags & 2)


class Worker:
    def __init__(self, path, document=7, ticket=None, width=320, height=100, **options):
        self.document, self.operation = document, 0
        self.view = {"width": width, "height": height, "scale": 1, "scroll": 0, "clock": 0}
        self.child = subprocess.Popen(
            [path, str(document) if ticket is None else ticket], cwd="/", env={},
            close_fds=True, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
            stderr=subprocess.PIPE, bufsize=0, **options)

    def __enter__(self):
        return self

    def __exit__(self, *_):
        # INVARIANT: no test leaves a child behind, whatever it asserted.
        if self.child.poll() is None:
            self.child.kill()
        self.child.wait()
        for pipe in (self.child.stdin, self.child.stdout, self.child.stderr):
            pipe.close()

    def read(self, count, deadline):
        data = bytearray()
        with selectors.DefaultSelector() as events:
            events.register(self.child.stdout, selectors.EVENT_READ)
            while len(data) < count:
                if not events.select(max(0, deadline - time.monotonic())):
                    raise TimeoutError("worker reply")
                chunk = os.read(self.child.stdout.fileno(), count - len(data))
                if not chunk:
                    raise EOFError
                data.extend(chunk)
        return bytes(data)

    def reply(self):
        deadline = time.monotonic() + DEADLINE
        header = self.read(REPLY.size, deadline)
        size = REPLY.unpack(header)[6]
        if size > 16 << 20:
            raise ValueError("oversized frame")
        return Reply(header, self.read(size, deadline))

    def ready(self):
        reply = self.reply()
        expected = REPLY.pack(b"BLR1", self.document, 0, 0, 0, 0, 0, 0, 0, 0, NEVER)
        actual = REPLY.pack(reply.magic, reply.document, reply.operation, reply.flags, reply.zero,
                            reply.errors, reply.length, reply.width, reply.height, reply.content,
                            reply.wait)
        if actual != expected:
            raise ValueError("wrong announcement")

    def packet(self, action, body=b"", x=0, y=0, **view):
        self.operation += 1
        self.view.update(view)
        v = self.view
        return REQUEST.pack(b"BLP1", self.document, self.operation, action, v["scale"], 0,
                            len(body), v["width"], v["height"], v["scroll"], x, y,
                            v["clock"], 0) + body

    def send(self, action, body=b"", **fields):
        self.raw(self.packet(action, body, **fields))
        reply = self.reply()
        if ((reply.magic, reply.document, reply.operation, reply.zero)
                != (b"BLR1", self.document, self.operation, 0)):
            raise ValueError("wrong reply")
        size = self.view["width"] * self.view["height"] * 4
        if reply.length != (size if reply.flags & 1 else 0):
            raise ValueError("wrong frame size")
        return reply

    def raw(self, data):
        try:
            self.child.stdin.write(data)
        except BrokenPipeError:
            pass

    def open(self, source, **view):
        self.ready()
        return self.send(OPEN, source if isinstance(source, bytes) else source.encode(), **view)

    def status(self):
        """Wait for an exit the worker chose, with nothing left in its pipes."""
        code = self.child.wait(timeout=DEADLINE)
        if self.child.stdout.read() or self.child.stderr.read():
            raise ValueError("output from a failed worker")
        return code

    def stop(self):
        self.child.kill()
        if self.child.wait(timeout=1) != -signal.SIGKILL:
            raise RuntimeError("unconfirmed kill")
