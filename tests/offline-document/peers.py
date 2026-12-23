"""Exercise the supervisor against scripted peers that break one rule each.

The real worker cannot emit a stale, surplus or stalled reply on request.
These children never see a document parser, a VM or the browser."""
import os
from pathlib import Path
import signal
import sys
import tempfile
import time
import unittest

import supervisor

PEER = """#!{python} -IS
import os, struct, sys, time
def out(data, fd=1):
    while data:
        data = data[os.write(fd, data):]
document = int(sys.argv[2])
reply = struct.pack("<4sIII", b"PIX1", document, 1, 128000) + b"\\xff" * 128000
def request():
    while os.read(0, 65536):
        pass
{body}
"""


class Peers(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)

    def exchange(self, body, document=7, data=b"request"):
        peer = self.root / "peer"
        peer.write_text(PEER.format(python=sys.executable, body=body))
        peer.chmod(0o700)
        start = time.monotonic()
        # Popen reaps on exit from exchange. A surviving zombie or running
        # child would make this process-wide wait return instead of failing.
        try:
            return supervisor.exchange(peer, document, data)
        finally:
            self.assertLess(time.monotonic() - start, 3)
            with self.assertRaises(ChildProcessError):
                os.waitpid(-1, os.WNOHANG)

    def refuse(self, error, body, **options):
        with self.assertRaises(error):
            self.exchange(body, **options)
        # A refusal retires only its child. The next ticket still works.
        self.accept()

    def accept(self):
        status, output = self.exchange("request(); out(reply)", document=8)
        self.assertEqual(status, 0)
        self.assertEqual(supervisor.accept(8, status, output), b"\xff" * 128000)

    def test_stale_or_malformed_reply(self):
        for change in (
            "struct.pack('<4sIII', b'PIX1', document - 1, 1, 128000) + reply[16:]",
            "struct.pack('<4sIII', b'PIX1', document, 2, 128000) + reply[16:]",
            "struct.pack('<4sIII', b'PIX1', document, 1, 127999) + reply[16:]",
            "b'PIX2' + reply[4:]", "reply[:-1]", "b''", "reply[:-1] + b'\\xfe'",
        ):
            with self.subTest(change):
                self.refuse(ValueError, f"request(); out({change})")

    def test_excess_output(self):
        # Each peer would block or linger after the surplus. The refusal
        # itself must end it before the wall deadline is reached.
        for body in (
            "request(); out(reply + b'x'); time.sleep(9)",
            "request(); out(reply + reply)",
            "request(); out(b'x', 2); time.sleep(9)",
            "request(); out(reply); out(b'x', 2)",
        ):
            with self.subTest(body):
                self.refuse(ValueError, body)

    def test_failure_with_output_or_signal(self):
        for body in (
            "request(); out(reply); sys.exit(3)",
            "request(); out(b'x'); sys.exit(3)",
            f"request(); os.kill(os.getpid(), {int(signal.SIGTERM)})",
        ):
            with self.subTest(body):
                self.refuse(ValueError, body)

    def test_stalls_share_one_deadline(self):
        # Neither closing both outputs nor a complete frame ends the clock.
        for body in (
            "request(); time.sleep(9)",
            "request(); out(reply); time.sleep(9)",
            "request(); out(reply); os.close(1); os.close(2); time.sleep(9)",
        ):
            with self.subTest(body):
                self.refuse(TimeoutError, body)

    def test_unread_request(self):
        # The study's packet fits a pipe buffer. A larger body proves that
        # a peer which never reads cannot block the write side forever.
        self.refuse(RuntimeError, "time.sleep(9)", data=bytes(1 << 20))


if __name__ == "__main__":
    unittest.main(verbosity=2)
