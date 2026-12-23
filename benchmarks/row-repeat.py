"""Repeat the retained row probes in fresh processes on a shared Linux host."""

from pathlib import Path
import runpy
import sys

driver = runpy.run_path(Path(__file__).with_name("paint-work.py"))
# Give the shortest, cheapest intervals the most repetitions. Each process
# pair sees a fresh style map. Avoid pooling intervals across maps.
REPEATS = {"1000": 20, "10000": 6, "100000": 6}


def repeat(probes):
    for case, count in REPEATS.items():
        driver["compare"](probes, case)
        for run in range(count):
            print("# run", run)
            rows = driver["capture"](probes, case, "layout")
            for column, stage in enumerate(("wide", "narrow")):
                a = [row[column] for row in rows]
                b = [row[column + 2] for row in rows]
                # Pair before summarizing to limit drift. Keep the same
                # median and unscaled MAD as the full layout reports.
                delta = [y - x for x, y in zip(a, b, strict=True)]
                stats = driver["summary"]
                print("# summary", stage, *stats(a), *stats(b), *stats(delta))
    print("# complete")


if __name__ == "__main__":
    _, base, candidate = sys.argv
    repeat((base, candidate))
