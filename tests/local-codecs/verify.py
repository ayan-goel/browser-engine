"""The child accepts one bounded image over stdin and returns no partial data."""
from pathlib import Path
from subprocess import PIPE, run
import sys

HERE = Path(__file__).resolve().parent
WORK = Path(sys.argv[1]).resolve()
CHILD = WORK / "Images.app/Contents/MacOS/Decode"


def check(mode, data, accepted=False):
    result = run([CHILD, mode], cwd="/", env={}, input=data, stdout=PIPE, stderr=PIPE, timeout=5)
    if result.stderr or result.returncode != (0 if accepted else 2):
        raise RuntimeError(f"unexpected {mode} exit {result.returncode} on {len(data)} bytes")
    if not accepted:
        if result.stdout:
            raise RuntimeError("partial image escaped")
        return
    if len(result.stdout) != 8 + 120 * 60 * 4:
        raise RuntimeError("wrong output size")
    run([WORK / "paint"], input=result.stdout, env={}, cwd="/", timeout=5, check=True)


for kind, other in [("webp", "avif"), ("avif", "webp")]:
    original = (HERE / ("pattern." + kind)).read_bytes()
    check(kind, original, True)
    check(other, original)
    check(kind, b"")
    check(kind, original[:12])
    check(kind, original[:-8])
    check(kind, bytes((1 << 20) + 1))
    check(kind, original, True)
    print(kind, "five refusals and exact recovery")
