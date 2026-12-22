"""Compare two Linux probe builds on fixed inputs. Run from their parent directory."""

from pathlib import Path
from statistics import median
from subprocess import check_output, run
from tempfile import TemporaryFile

BUILDS = ("base", "compact")
CASES = [
    f"{tree}-{density}"
    for tree in ("visible", "hidden")
    for density in ("literal", "sparse", "dense")
]


def compare(name):
    # Compare the streams directly, avoiding a second full scene in memory.
    with TemporaryFile(dir=".") as left, TemporaryFile(dir=".") as right:
        for build, output in zip(BUILDS, (left, right)):
            run([f"./{build}/probe", name, "compare"], stdout=output, check=True, timeout=30)
            output.seek(0)
        while True:
            chunk = left.read(65536)
            if chunk != right.read(65536):
                raise ValueError(f"{name} output changed")
            if not chunk:
                break
        print("# equal", name, left.tell(), flush=True)


def summarize(label, values):
    # Adjacent paired differences retain drift information. Medians and
    # unscaled MAD limit sensitivity to individual noisy process launches.
    def stats(samples):
        mid = median(samples)
        return mid, median(abs(x - mid) for x in samples)

    base, compact = zip(*values)
    changes = [b - a for a, b in values]
    print("#", label, *stats(base), *stats(compact), *stats(changes), min(changes), max(changes))


def measure(name):
    metrics = ("live_KiB", "peak_KiB", "css_ns", "layout_ns", "resize_ns")
    print("# phase pair build case html resources nodes styles capacity computed entry wide narrow", *metrics)
    pairs = []
    reference = None
    for phase, count in (("warmup", 3), ("sample", 20)):
        for pair in range(1, count + 1):
            results = {}
            for build in BUILDS if pair % 2 else reversed(BUILDS):
                row = check_output([f"./{build}/probe", name], text=True, timeout=30).split()
                case = row[:6] + row[8:10]
                if not reference:
                    reference = case
                if len(row) != 15 or case != reference or row[0] != name:
                    raise ValueError(f"{name} changed inputs, style capacity or heights")
                results[build] = tuple(map(int, row[10:]))
                if min(results[build][:2]) <= 0:
                    raise ValueError("missing resident reading")
                print(phase, pair, build, *row)
            if phase == "sample":
                pairs.append([results[b] for b in BUILDS])
    print("# metric base MAD compact MAD change MAD min_change max_change")
    for i, label in enumerate(metrics):
        summarize(label, [(a[i], b[i]) for a, b in pairs])


def load():
    print("# load", *Path("/proc/loadavg").read_text().split()[:3])


if __name__ == "__main__":
    load()
    for case in ["index", "guide", "color", "1000", "10000", "100000", *CASES]:
        compare(case)
    for case in CASES:
        measure(case)
    load()
    print("# complete")
