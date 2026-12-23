"""Compare two local paint probes using alternating retained processes."""

from contextlib import ExitStack
from os import getloadavg
from pathlib import Path
from select import select
from statistics import median
from subprocess import PIPE, Popen, run
import sys
import re

CASES = ("index", "guide", "color", "1000", "10000", "100000")
WARM = 3
PAIRS = 20


def compare(probes, case):
    # Compare full scenes and buffers in separate processes before sampling.
    # Limit peak driver memory to the two streams for one case.
    left, right = [
        run([probe, case, "compare"], stdout=PIPE, check=True, timeout=60).stdout
        for probe in probes
    ]
    if not left or left != right:
        raise ValueError(f"scene or frame mismatch for {case}")
    print("# equal bytes", len(left))


def read(child):
    if not select([child.stdout], [], [], 60)[0]:
        raise TimeoutError("paint probe stalled")
    line = child.stdout.readline()
    if not line:
        raise ValueError("incomplete probe")
    return line.strip()


def peak(child):
    status = Path(f"/proc/{child.pid}/status").read_text().splitlines()
    row = next(line for line in status if line.startswith("VmHWM:"))
    return int(row.split()[1])


def darwin_peak(report):
    # Darwin time reports bytes for the one child it waits on. Refuse
    # ambiguous readings rather than reusing another case's high water.
    peaks = re.findall(r"^\s*([0-9]+)\s+maximum resident set size$", report, re.M)
    if len(peaks) != 1 or int(peaks[0]) <= 0:
        raise ValueError("Expected one positive resident peak")
    return int(peaks[0])


def capture(probes, case, action="paint"):
    darwin = sys.platform == "darwin"
    with ExitStack() as stack:
        children = []
        for probe in probes:
            command = [probe, case]
            if darwin:
                command = ["/usr/bin/time", "-l", *command]
            child = stack.enter_context(
                Popen(command, stdin=PIPE, stdout=PIPE, stderr=PIPE if darwin else None, text=True)
            )
            stack.callback(child.kill)
            children.append(child)
            header = read(child)
            if child is children[0]:
                expected = header
            elif header != expected:
                raise ValueError("different workloads")
        print("# workload", header)
        rows = []
        for index in range(-WARM, PAIRS):
            # Alternate which build runs first to balance local clock drift.
            order = (0, 1) if index % 2 == 0 else (1, 0)
            result = {}
            for slot in order:
                child = children[slot]
                child.stdin.write(action + "\n")
                child.stdin.flush()
                first, second = map(int, read(child).split())
                if min(first, second) <= 0:
                    raise ValueError("invalid interval")
                result[slot] = first, second
            row = result[0] + result[1]
            print(case, index, order[0], *row)
            if index >= 0:
                rows.append(row)
        if not darwin:
            print("# peak_KiB", *(peak(child) for child in children))
        for child in children:
            child.stdin.close()
            if child.wait(timeout=60) != 0 or child.stdout.read():
                raise ValueError("failed or unexpected output")
        if darwin:
            print("# peak_bytes", *(darwin_peak(child.stderr.read()) for child in children))
        return rows


def summary(values):
    # Keep pauses in the sample. Median and unscaled MAD limit their influence.
    mid = median(values)
    return mid, median(abs(value - mid) for value in values)


def main(base, candidate, cases=CASES, stages=("scroll", "repaint"), action="paint"):
    probes = base, candidate
    fields = [f"{stage}{i}_ns" for i in (0, 1) for stage in stages]
    print("# case index first_slot", *fields)
    print("# summary stage base_med_mad candidate_med_mad paired_delta_med_mad_ns")
    for case in cases:
        print("# load", *getloadavg())
        compare(probes, case)
        rows = capture(probes, case, action)
        for i, stage in enumerate(stages):
            left = [row[i] for row in rows]
            right = [row[i + 2] for row in rows]
            changes = [b - a for a, b in zip(left, right, strict=True)]
            print("# summary", stage, *summary(left), *summary(right), *summary(changes))
    print("# load", *getloadavg())
    print("# complete")


if __name__ == "__main__":
    main(*sys.argv[1:])
