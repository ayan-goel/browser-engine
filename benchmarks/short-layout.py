"""Measure full layout, then trace replay, allocation requests and v4 fuel."""
from pathlib import Path
import runpy
from struct import pack, pack_into
from subprocess import check_output
import sys

from page_document import packet

ROOT = Path(__file__).parent
nested = runpy.run_path(ROOT / "nested-cost.py")
driver = nested["driver"]
REPLAY = ("index", "guide", "color", "1000", "short", "latin", "mixed", "marks")
CASES = (*REPLAY, "limit", "10000", "100000")
GUEST = REPLAY


def wide(case):
    return 2048 if case in ("latin", "mixed", "marks", "limit") else 1024


def counts(sides):
    print("# case width base_calls base_bytes candidate_calls candidate_bytes")
    for case in CASES:
        left, right = [check_output([side / "allocations", case, "allocations"],
                                    text=True, timeout=60) for side in sides]
        if left != right:
            raise ValueError(f"allocation drift for {case}")
        for width, line in zip((wide(case), 320), left.splitlines(), strict=True):
            name, w, calls, size = line.split()
            if (name, int(w)) != (case, width) or not 0 < int(calls) <= int(size):
                raise ValueError(f"invalid allocation counters {line}")
            print(line, calls, size)


def request(case, html, width):
    data = bytearray(packet(html, 3, width=width, height=96))
    if case == "color":
        # Preserve the v4 map's key ordering and exact relative sheet name.
        # Without these records the guest would measure the missing-image path.
        for key in ("./color.css", "pattern.gif", "pattern.jpg", "pattern.png"):
            content = (ROOT.parent / "tests/fixtures" / key).read_bytes()
            role = 1 if key.endswith("css") else 2
            data += pack("<BHI", role, len(key), len(content)) + key.encode() + content
        pack_into("<I", data, 28, len(data) - 32)
    return data


def pages(sides):
    print("# case width reply_bytes base_fuel base_memory candidate_fuel candidate_memory")
    for case in GUEST:
        html, other = [check_output([side / "timing", case, "html"]) for side in sides]
        if html != other:
            raise ValueError(f"HTML mismatch for {case}")
        for width in (wide(case), 320):
            data = request(case, html, width)
            first, second = [check_output([side / "reference", "--page"], input=data, timeout=5)
                             for side in sides]
            if first != second or first[:4] != b"BE\x04\x06" or len(first) < 46 + width * 96 * 4:
                raise ValueError(f"native refusal or mismatch for {case}")
            costs = [nested["guest"](side, data, first, False) for side in sides]
            print(case, width, len(first), *costs[0][:2], *costs[1][:2], flush=True)


if __name__ == "__main__":
    mode, base, candidate = sys.argv[1:]
    paths = Path(base), Path(candidate)
    if mode in ("layout", "replay"):
        program, cases = ("timing", CASES) if mode == "layout" else ("replay", REPLAY)
        driver["main"](*(side / program for side in paths), cases, ("wide", "narrow"), "layout")
    else:
        {"alloc": counts, "guest": pages}[mode](paths)
