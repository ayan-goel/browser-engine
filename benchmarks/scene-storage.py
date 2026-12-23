"""Compare three native builds and both positioning-capable guests offline."""
from pathlib import Path
import runpy
from subprocess import check_output
import sys

from page_document import packet

nested = runpy.run_path(Path(__file__).with_name("nested-cost.py"))


def equal(commands):
    first = check_output(commands[0], timeout=60)
    if not first or any(check_output(cmd, timeout=60) != first for cmd in commands[1:]):
        raise ValueError(f"output mismatch for {commands}")
    return first


def controls(sides):
    print("# case stream_bytes width calls old_bytes base_bytes candidate_bytes")
    for name in nested["CASES"]:
        stream = len(equal([[side / "allocations", name, "compare"] for side in sides]))
        rows = [list(nested["allocations"](side, name)) for side in sides]
        for width, *values in zip((1024, 320), *rows, strict=True):
            calls, sizes = zip(*values, strict=True)
            old, base, candidate = sizes
            # These are exact allocator requests. Any added call or ordinary
            # drift invalidates the comparison, even on a smaller total.
            if len(set(calls)) != 1:
                raise ValueError(f"call count drift for {name} at {width}")
            if name in nested["NESTED"]:
                if not old <= candidate < base:
                    raise ValueError(f"unexpected nested sizes for {name}: {sizes}")
            elif len(set(sizes)) != 1:
                raise ValueError(f"ordinary drift for {name}: {sizes}")
            print(name, stream, width, calls[0], *sizes, flush=True)


def layers(sides):
    probes = [side / "layers" for side in sides]
    stream = equal([[probe, "compare"] for probe in probes])
    rows = [check_output([probe, "counts"], text=True, timeout=60).splitlines()
            for probe in probes]
    print("# layers stream_bytes width calls base_bytes candidate_bytes base_scene scene item")
    for width, a, b in zip((1024, 320), *rows, strict=True):
        w, calls, total, scene, item = map(int, a.split())
        v, count, size, compact, other = map(int, b.split())
        if (w, v, count, other) != (width, width, calls, item) or not (
            0 < calls <= size <= total and 0 < compact < scene and item > 0
        ):
            raise ValueError(f"invalid layers measurements {a} {b}")
        print("layers", len(stream), width, calls, total, size, scene, compact, item)
    return equal([[probe, "html"] for probe in probes])


def page(sides, name, html, offset, mask):
    # The v4 style byte follows the two dimensions and document offset.
    # Both native references and both guests receive this exact packet.
    request = bytearray(packet(html, 3, width=320, height=96, offset=offset))
    request[40] = mask
    frames = [check_output([side / "reference", "--page"], input=request, timeout=5)
              for side in sides]
    expected = frames[0]
    if expected != frames[1] or expected[:4] != b"BE\x04\x06" or len(expected) < 46 + 320 * 96 * 4:
        raise ValueError(f"native frame mismatch or refusal for {name}")
    # Unlike the historic study, both builds must finish all replies.
    base, candidate = [nested["guest"](side, request, expected, False) for side in sides]
    print(name, offset, mask, len(expected), *base[:2], *candidate[:2], flush=True)


def main(root):
    old, base, candidate = (root / name for name in ("old", "base", "candidate"))
    controls([old, base, candidate])
    sides = [base, candidate]
    mixed = layers(sides)
    print("# case offset mask reply_bytes base_fuel base_memory candidate_fuel candidate_memory")
    for name in (*nested["NESTED"], "index", "guide"):
        html = equal([[side / "allocations", name, "html"] for side in sides])
        offset = 43 + (20 * int(name.split("-")[1]) if name.startswith("prefix-") else 0)
        page(sides, name, html, offset, 0)
    for mask in range(4):
        page(sides, "layers", mixed, 13, mask)


if __name__ == "__main__":
    main(Path(sys.argv[1]))
