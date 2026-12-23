"""Generate only synthetic pages. Keep requests, exceptions and pixels out of logs."""
import itertools
import os
from pathlib import Path
import signal
import subprocess
import sys
import unittest

import supervisor

WORKER, REFERENCE = map(Path, sys.argv[1:])
DOCUMENTS = itertools.count(1)
LIMIT = 16 * 1024
START = b'<p id="out">idle</p>'


def page(script):
    return START + b"<script>" + script.encode() + b"</script>"


def packet(document, body, operation=1):
    return supervisor.HEADER.pack(b"DOC1", document, operation, len(body)) + body


class Study(unittest.TestCase):
    def refuse(self, document, data, status=2):
        result, output = supervisor.exchange(WORKER, document, data)
        self.assertEqual(result, status)
        self.assertEqual(len(output), 0)

    def success(self, number, length=None):
        # Only the worker performs the arithmetic and concatenation. The
        # native reference paints the final literal paragraph separately.
        source = page(f"""
            const out = document.getElementById('out');
            out.textContent = 'Café ' + ({number} + 7);
            setTimeout(() => out.textContent += 'D', 8);
            Promise.resolve().then(() => out.textContent += 'A');
        """) + b"""<script type="text/javascript">
            out.textContent += 'B';
            setTimeout(() => queueMicrotask(() => out.textContent += 'C'), 2);
        </script>"""
        if length:
            source = source.ljust(length)
        document = next(DOCUMENTS)
        status, output = supervisor.exchange(WORKER, document, packet(document, source))
        self.assertEqual(status, 0)
        pixels = supervisor.accept(document, status, output)
        expected = subprocess.check_output(
            [REFERENCE, str(number + 7)], timeout=2, cwd="/", env={},
            stdin=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
        )
        self.assertTrue(pixels == expected)
        return document, output

    def test_order_boundaries_and_replacement(self):
        # Vary both HTML and JS bytes per run while keeping the oracle exact.
        seed = os.getpid()
        old, first = self.success(seed, LIMIT - 1)
        current, second = self.success(seed + 1, LIMIT)
        self.assertTrue(first[16:] != second[16:])
        with self.assertRaises(ValueError):
            supervisor.accept(current, 0, first)
        self.refuse(next(DOCUMENTS), packet(old, page("throw Error()")))

    def test_reply(self):
        document, reply = self.success(10)
        for invalid in (reply[:-1], reply + b"x", b"BAD!" + reply[4:],
                        reply[:8] + bytes(4) + reply[12:],
                        reply[:12] + bytes(4) + reply[16:], reply[:-1] + b"\x00"):
            with self.assertRaises(ValueError):
                supervisor.accept(document, 0, invalid)
        with self.assertRaises(ValueError):
            supervisor.accept(document, 3, reply)

    def test_framing(self):
        body = page("throw Error()")
        for change in (
            lambda d, p: b"BAD!" + p[4:], lambda d, p: p[:15],
            lambda d, p: p[:-1], lambda d, p: p + b"x", lambda d, p: p + p,
            lambda d, p: packet(0, body), lambda d, p: packet(d, body, 0),
            lambda d, p: packet(d, body, 2), lambda d, p: packet(d, b""),
            lambda d, p: packet(d, body.ljust(LIMIT + 1)),
            lambda d, p: p[:12] + b"\xff" * 4,
            lambda d, p: packet(d, body + b"\xff"),
            lambda d, p: packet(d, body + b"\0"),
        ):
            d = next(DOCUMENTS)
            self.refuse(d, change(d, packet(d, body)))

    def test_ticket(self):
        # Only one canonical nonzero u32 may name the document. An alias
        # would let two spellings claim the same reply identity.
        data = packet(1, page("throw Error()"))
        self.refuse(1, data, 3)
        for ticket in ("0", "01", "+1", " 1", "-1", "4294967297", "one", ""):
            with self.subTest(ticket):
                self.refuse(ticket, data)

    def test_policy_before_execution(self):
        # A preceding throw distinguishes whole-document refusal from
        # executing part of a page and ignoring a forbidden later script.
        for tail in (
            b'<script src="local"></script>', b'<script type="module"></script>',
            b'<script defer></script>', b'<script>throw Error()',
            b'<img src="local">', b'<a href="next">', b'<form></form>',
            b"<script>try { fetch('data') } catch {}</script>",
            b"<script>document.getElementById('out').requestSubmit()</script>",
            b"<script>import('local')</script>", b"<script>readFile('local')</script>",
            b"<script>location = 'next'</script>",
            b"<script>\n--> throw Error()</script>",
            b"<script>Error.prepareStackTrace = step</script>",
            b"<script>out['textContent']</script>", b"<script>let i = `1`</script>",
            b"<script>let i // 1</script>", b"<script>\\u0069</script>",
            b"<script>out.textContent = '<p>'</script>", b"<script></script>",
            b"<SCRIPT>i</SCRIPT>", b"<!-- i -->", b"tail",
        ):
            d = next(DOCUMENTS)
            self.refuse(d, packet(d, page("throw Error()") + tail))
        for body in (START, b"<script>1</script>", page("1") * 2, b" " + page("1"),
                     b'<p id="out">next</p><script>1</script>'):
            d = next(DOCUMENTS)
            self.refuse(d, packet(d, body))

    def test_terminal_failures(self):
        for source, status in (
            ("throw Error()", 3), ("let =", 3),
            ("setTimeout(() => { throw Error() })", 3),
            ("queueMicrotask(() => { throw Error() })", 3),
            ("for (;;) {}", 10), ("Promise.resolve().then(() => { for (;;) {} })", 10),
            ("new ArrayBuffer(67108864)", 12),
            ("function step() { return 1 + step() } step()", 11),
            ("try { for (let i=0;i<1001;i++) queueMicrotask(() => {}) } catch {}", 13),
            ("setInterval(() => {}, 0)", 14),
            ("for (let i=0;i<1001;i++) setTimeout(() => {}, 1)", 14),
            ("setInterval(() => {}, 9007199254740991)", 14),
            ("Promise.resolve().then(() => { throw Error() }); "
             "document.getElementById('out').textContent = 'late'", 3),
            # A refusal inside a job must hide every edit made around it.
            ("queueMicrotask(() => { try { for (let i=0;i<1001;i++) queueMicrotask(() => {}) }"
             " catch {} document.getElementById('out').textContent = 'late' })", 13),
        ):
            d = next(DOCUMENTS)
            self.refuse(d, packet(d, page(source)), status)
        self.success(20)

    def test_deadline_includes_eof(self):
        # Leave the pipe open after a full request. Early execution would
        # exit with a script error instead of requiring a forced reap.
        d = next(DOCUMENTS)
        result, output = supervisor.exchange(
            WORKER, d, packet(d, page("throw Error()")), hold_open=True
        )
        self.assertEqual(result, -signal.SIGKILL)
        self.assertEqual(len(output), 0)
        self.success(30)


if __name__ == "__main__":
    unittest.main(argv=[sys.argv[0]], verbosity=2)
