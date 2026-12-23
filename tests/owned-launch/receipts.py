"""Check the ordered receipts from the sole wait4 owner."""
import sys

# Only a requirement failure establishes a pin mismatch. SIGKILL by itself
# also occurs on cleanup after an unrelated validation or transport error.
EXPECTED = (
    ("hello-a 0 AR exit 0", 0, 0),
    ("hello-b 0 BR exit 0", 0, 0),
    ("changed-hash -67050 - signal 9", 0, 0),
    ("wrong-id -67050 - signal 9", 0, 0),
    ("cooperative 0 AR signal 15", 0, 250),
    ("resistant 0 AR signal 9", 250, 5000),
)


def validate(text):
    lines = text.splitlines()
    if len(lines) != len(EXPECTED):
        raise ValueError("incomplete or extra receipts")
    for line, (expected, earliest, latest) in zip(lines, EXPECTED):
        prefix, grace, cpu, rss = line.rsplit(" ", 3)
        if prefix != expected or not earliest <= int(grace) <= latest:
            raise ValueError("unexpected disposition for " + expected.split()[0])
        # A never-resumed child may have zero usage. Executed controls
        # must supply nonempty per-child evidence within both S03 bounds.
        minimum = 0 if " -67050 " in expected else 1
        if not minimum <= int(cpu) <= 3_000_000 or not minimum <= int(rss) <= 256 << 20:
            raise ValueError("missing or excessive wait4 usage")


if __name__ == "__main__":
    validate(sys.stdin.read())
