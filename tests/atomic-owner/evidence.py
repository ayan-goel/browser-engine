"""Independent checks of Darwin nm -uj output and complete fixture runs."""
import sys


def check_imports(text):
    # Darwin fork(2) restricts the copied process. Reject even compiler-added
    # calls outside the reviewed subset of sigaction(2)'s safe functions.
    allowed = {"__exit", "_alarm", "_close", "_pause", "_signal", "_write"}
    if sorted(text.splitlines()) != sorted(allowed):
        raise ValueError("unexpected worker imports")


def check_transcript(text):
    header, *records = text.split("\n")
    if header != "preflight rejected hash and role" or len(records) != 4 or records[-1]:
        raise ValueError("incomplete or extra evidence")
    # Only the resistant worker must be waitable through the entire grace
    # period. A forced signal alone cannot establish a failed graceful stop.
    cases = (
        ("full 8 exit 0", 0, 0),
        ("stop 4 signal 15", 0, 250),
        ("resistant 4 signal 9", 250, 4999),
    )
    for record, (expected, earliest, latest) in zip(records[:-1], cases):
        prefix, *numbers = record.rsplit(" ", 3)
        if prefix != expected or any(not n.isascii() or not n.isdecimal() for n in numbers):
            raise ValueError("unexpected worker result")
        elapsed, cpu, peak = map(int, numbers)
        if not earliest <= elapsed <= latest:
            raise ValueError("unexpected SIGTERM interval")
        if not 0 < cpu <= 3_000_000 or not 0 < peak <= 256 << 20:
            raise ValueError("missing or excessive worker usage")


if __name__ == "__main__":
    {"imports": check_imports, "receipts": check_transcript}[sys.argv[1]](sys.stdin.read())
