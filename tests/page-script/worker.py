"""Drive the built worker over its two pipes, as the launcher does.

usage: worker.py <worker built with worker.sh --unconfined>
Linux has no reviewed sandbox. This checks the exchange and the limits. The
Mac checks of the packaged app run the confined worker.
"""
import struct
import subprocess
import sys
import time

WORKER = sys.argv[1]
IDS = (1, 2, 3)
ADDRESS = b"https://a.test/"
NEEDS, DOCUMENT, UNCHANGED = 13, 14, 15


def packet(html, tag=12, presses=()):
    body = struct.pack("<HHQBB", 1100, 900, 1_767_225_600_000, 1, len(presses))
    body += struct.pack(f"<{len(presses)}I", *presses)
    body += struct.pack("<H", len(ADDRESS)) + ADDRESS + struct.pack("<I", len(html)) + html
    return b"BE\x04" + bytes([tag]) + struct.pack("<QQQI", *IDS, len(body)) + body


def run(data, args=("1", "2", "3", "--page-script"), **streams):
    begin = time.monotonic()
    pipes = {"stdout": subprocess.PIPE, "stderr": subprocess.PIPE, "env": {}, "cwd": "/", "timeout": 20, **streams}
    if "stdin" not in streams:
        pipes["input"] = data
    done = subprocess.run([WORKER, *args], **pipes)
    assert not done.stderr, "a worker wrote a diagnostic"
    return done, time.monotonic() - begin


def reply(html, presses=()):
    done, took = run(packet(html, presses=presses))
    assert done.returncode == 0, done.returncode
    assert done.stdout[:3] == b"BE\x04" and struct.unpack("<QQQ", done.stdout[4:28]) == IDS
    return done.stdout[3], done.stdout[32:], took


tag, body, _ = reply(b"<p id=p>before<script>document.getElementById('p').textContent = 'after it ran'</script>")
assert tag == DOCUMENT and b"after it ran" in body and b"<script" not in body, body
tag, body, _ = reply(b"<p>x<script src=app.js></script>")
assert tag == NEEDS and body == b"\x01\x15\x00https://a.test/app.js", body
# A press repeats the run and then reaches the element with that number.
BUTTON = b"<button>A</button><script>document.querySelector('button').onclick = e => e.target.textContent = 'B'</script>"
tag, body, _ = reply(BUTTON)
number = int(body.split(b'data-be-press="')[1].split(b'"')[0])
tag, body, _ = reply(BUTTON, (number,))
assert tag == DOCUMENT and b">B</button>" in body, body
assert reply(BUTTON, (999,))[0] == UNCHANGED
# One long task may use the whole budget. It is not cut off at 100 ms.
LONG = (b"<p id=p>before<script>let n = 0; for (let i = 0; i < 1e7; i++) n += i;"
        b"document.getElementById('p').textContent = 'after it ran'</script>")
tag, body, took = reply(LONG)
assert tag == DOCUMENT and took > 0.1, (tag, took)
# Every limit leaves the server's page.
for hostile in (b"for (;;) {}", b"const a = []; for (;;) a.push(new Array(1e5).fill(1))",
                b"(function f() { f() })(); for (;;) Promise.resolve().then(() => {})",
                b"function f() { Promise.resolve().then(f); f.n = 1 } f()"):
    tag, body, took = reply(b"<p>text<script>document.body.textContent = ''; " + hostile + b"</script>")
    assert tag == UNCHANGED and not body and took < 2.2, (hostile, tag, took)

good = packet(b"<p>x")
for args in ((), ("1", "2", "3"), ("1", "2", "3", "--page"), ("1", "2", "4", "--page-script"),
             ("0", "2", "3", "--page-script"), ("1", "2", "3", "--page-script", "x")):
    done, _ = run(good, args)
    assert done.returncode != 0 and not done.stdout, args
for bad in (b"", good[:-1], good[:20], packet(b"<p>x", 3)):
    done, _ = run(bad)
    assert done.returncode != 0 and not done.stdout
with open(WORKER, "rb") as file:
    done, _ = run(None, stdin=file)
    assert done.returncode != 0 and not done.stdout, "read a file instead of a pipe"
print("Page script worker kept its exchange and every limit")
