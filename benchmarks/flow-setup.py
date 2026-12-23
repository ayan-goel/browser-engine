"""Read paired setup observations from the instrumented line probes."""
from contextlib import redirect_stdout
from io import StringIO
from os import getloadavg
from pathlib import Path
import runpy
import sys

driver = runpy.run_path(Path(__file__).with_name("paint-work.py"))
WARM = driver["WARM"]
PAIRS = driver["PAIRS"]
summary = driver["summary"]


def samples(lines):
    # Each probe first makes two reference layouts and repeats them with
    # ordinary measurement. Require both pairs before dropping them.
    if len(lines) != 2 * (2 + WARM + PAIRS):
        raise ValueError("incomplete or extra setup readings")
    times = []
    for i, line in enumerate(lines):
        width, setup, total = map(int, line.split())
        if width != (1024, 320)[i % 2] or not 0 < setup < total:
            raise ValueError("invalid width or setup interval")
        times.append(setup)
    return list(zip(times[4::2], times[5::2], strict=True))


def capture(base, candidate):
    dirs = Path(base), Path(candidate)
    print("# case index first_slot wide_base narrow_base wide_candidate narrow_candidate (setup ns)")
    for name in driver["CASES"]:
        print("# load", *getloadavg())
        # Reuse the same alternating schedule and scene checks. Discard
        # outer times because they include diagnostic writes.
        with redirect_stdout(StringIO()):
            driver["capture"]([d / "sample" for d in dirs], name, "layout")
        left, right = [samples((d / f"{name}.setup").read_text().splitlines()) for d in dirs]
        for i, (a, b) in enumerate(zip(left, right, strict=True), -WARM):
            print(name, i, i % 2, *a, *b)
        # Subtract inside each pair to reduce drift. Median and unscaled
        # MAD limit outlier influence without dropping scheduling pauses.
        for i, stage in enumerate(("wide", "narrow")):
            a, b = [[row[i] for row in side[WARM:]] for side in (left, right)]
            changes = [r - l for l, r in zip(a, b, strict=True)]
            print("# summary", stage, *summary(a), *summary(b), *summary(changes))
    print("# complete")


if __name__ == "__main__":
    capture(*sys.argv[1:])
