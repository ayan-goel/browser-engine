"""Paired Darwin RSS observations for the two ADR 085 source exports."""

import hashlib
import platform
import re
import statistics
import subprocess
from pathlib import Path

BEFORE = "dc63148"
AFTER = "5783bc7"
CASES = ("color", "1000", "10000", "100000")
STAGES = ("html", "css", "images", "fonts", "layout", "paint", "frame", "resize")
FRAME_BYTES = 1024 * 480 * 4


def sha(data):
    return hashlib.sha256(data).hexdigest()


def check_output(revision, case):
    result = subprocess.run(
        [f"{revision}/style-check", case], check=True, capture_output=True, timeout=10
    )
    sizes, inputs, work = result.stderr.decode().splitlines()
    html, frame = result.stdout[:-FRAME_BYTES], result.stdout[-FRAME_BYTES:]
    if not html or f" html_bytes={len(html)} " not in inputs:
        raise ValueError("incomplete reference")
    print(f"# {revision} {sizes} html_sha256={sha(html)} rgba_sha256={sha(frame)}")
    return inputs + " warmups=0 samples=2", work, html, frame


def observation(revision, case, inputs, work):
    # Darwin time waits for this one direct child. Its maximum resident set
    # size is in bytes. Never reuse a cumulative peak across cases or builds.
    result = subprocess.run(
        ["/usr/bin/time", "-l", f"{revision}/target/release/examples/offline", case, "0", "2"],
        check=True, capture_output=True, text=True,
    )
    peaks = re.findall(r"^\s*(\d+)\s+maximum resident set size$", result.stderr, re.M)
    if len(peaks) != 1 or int(peaks[0]) <= 0:
        raise ValueError("missing or ambiguous child peak")

    rows = result.stdout.splitlines()
    if len(rows) != 14 or rows[0] != inputs or rows[3] != work:
        raise ValueError("missing report or changed work")
    if rows[1] != "# case,phase,iteration," + ",".join(f"{s}_ns" for s in STAGES):
        raise ValueError("unexpected stages")
    times = []
    for iteration, row in enumerate((rows[2], rows[4]), 1):
        fields = row.split(",")
        if fields[:3] != [case, "sample", str(iteration)]:
            raise ValueError("unexpected iteration")
        values = list(map(int, fields[3:]))
        if len(values) != len(STAGES) or sum(values[:6]) != values[6]:
            raise ValueError("invalid frame partition")
        times.extend(values)
    return int(peaks[0]), times


def describe(values):
    # Keep the paired median separate from the difference of medians. Use
    # unscaled MAD to expose spread without giving outliers extra influence.
    center = statistics.median(values)
    spread = statistics.median(abs(v - center) for v in values)
    return f"median={center} mad={spread} min={min(values)} max={max(values)}"


def measure(case):
    print(f"# case={case}")
    before = check_output(BEFORE, case)
    if before != check_output(AFTER, case):
        raise ValueError("input, work or frame changed across builds")
    inputs, work = before[:2]
    print(inputs, work, sep="\n")
    samples = {BEFORE: [], AFTER: [], "paired_delta": []}
    # Warm the OS with three excluded pairs. Balance launch order over
    # twenty measured pairs to reduce drift. Every peak spans two renders.
    for phase, count in (("warmup", 3), ("sample", 20)):
        for pair in range(1, count + 1):
            order = (BEFORE, AFTER) if pair % 2 else (AFTER, BEFORE)
            peaks = {}
            for revision in order:
                peak, times = observation(revision, case, inputs, work)
                print(case, phase, pair, revision, peak, *times, sep=",", flush=True)
                peaks[revision] = peak
            if phase == "sample":
                for revision in order:
                    samples[revision].append(peaks[revision])
                samples["paired_delta"].append(peaks[AFTER] - peaks[BEFORE])
    for label, values in samples.items():
        print(f"# {case} {label} bytes n={len(values)} {describe(values)}")


if __name__ == "__main__":
    if platform.system() != "Darwin" or platform.machine() != "arm64":
        raise SystemExit("Run on Apple Silicon macOS.")
    print("# driver_sha256=" + sha(Path(__file__).read_bytes()))
    print("# case,phase,pair,revision,peak_bytes," + ",".join(
        f"{s}{i}_ns" for i in (1, 2) for s in STAGES
    ))
    for case in CASES:
        measure(case)
    print("# complete")
