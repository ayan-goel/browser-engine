"""Compare full layouts, then measure allocation and guest work separately."""
from pathlib import Path
import runpy
from subprocess import check_output, run
import sys

from page_document import packet

driver = runpy.run_path(Path(__file__).with_name("paint-work.py"))
NESTED = ("grid-1-512", "grid-32-512", "grid-128-128", "grid-128-512", "grid-128-2048",
          "offset-128-512", "prefix-128-512", "inline-64-512", "inline-128-512",
          "table-64-512", "mixed-1-512", "mixed-8-512", "mixed-32-512")
CASES = (*NESTED, *driver["CASES"])


def allocations(directory, case):
    cmd = [directory / "allocations", case, "allocations"]
    lines = check_output(cmd, text=True, timeout=60).splitlines()
    for width, row in zip((1024, 320), lines, strict=True):
        name, size, calls, requested = row.split()
        if (name, int(size)) != (case, width) or not 0 < int(calls) <= int(requested):
            raise ValueError(f"invalid allocation row {row}")
        yield int(calls), int(requested)


def counts(sides):
    print("# case width base_calls base_bytes candidate_calls candidate_bytes")
    for case in CASES:
        samples = [list(allocations(side, case)) for side in sides]
        if case not in NESTED and samples[0] != samples[1]:
            raise ValueError(f"ordinary allocation drift for {case}")
        for width, left, right in zip((1024, 320), *samples, strict=True):
            print(case, width, *left, *right)


def guest(directory, data, expected, allow_exhaustion):
    # The ordinary worker owns the fuel ceiling. A baseline without output
    # counts only as exhaustion, never as a matching frame.
    child = run([directory / "isolated-renderer", "1", "1", "3", "--page"],
                input=data, env={}, capture_output=True, timeout=5)
    fuel, memory, exhausted = child.stderr.decode().split()
    if not (0 < int(fuel) <= 500_000_000 and 0 < int(memory) <= 192 << 20):
        raise ValueError("invalid cost counters")
    if child.returncode == 0 and exhausted == "false" and child.stdout == expected:
        return fuel, memory, len(child.stdout)
    if (allow_exhaustion and exhausted == "true" and child.returncode == 1
            and not child.stdout):
        return fuel, memory, "fuel"
    raise ValueError(f"guest mismatch or failure in {directory}")


def pages(sides):
    print("# case offset native_bytes base_fuel base_memory base_bytes candidate_fuel "
          "candidate_memory candidate_bytes")
    for case in (*NESTED, "index", "guide"):
        html = [check_output([side / "timing", case, "html"]) for side in sides]
        if html[0] != html[1]:
            raise ValueError("different HTML")
        # Start three pixels into a line, beyond any enclosing prefix rows.
        offset = 43 + (20 * int(case.split("-")[1]) if case.startswith("prefix-") else 0)
        data = packet(html[0], 3, offset=offset, width=320, height=96)
        left, right = [check_output([side / "reference", "--page"], input=data, timeout=5)
                       for side in sides]
        if left != right or left[:4] != b"BE\x04\x06" or len(left) < 46 + 320 * 96 * 4:
            raise ValueError(f"native frame mismatch or refusal for {case}")
        baseline = guest(sides[0], data, left, case in ("inline-128-512", "grid-128-2048"))
        candidate = guest(sides[1], data, left, False)
        print(case, offset, len(left), *baseline, *candidate, flush=True)


if __name__ == "__main__":
    mode, base, candidate = sys.argv[1:]
    paths = Path(base), Path(candidate)
    if mode == "time":
        driver["main"](*(p / "timing" for p in paths), CASES, ("wide", "narrow"), "layout")
    else:
        {"alloc": counts, "guest": pages}[mode](paths)
