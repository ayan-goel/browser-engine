"""Per-process cutoffs for synthetic v4 pages, never remote input."""
import argparse
import resource
import subprocess
import sys
import time

from page_document import document, packet, sheet

FLAGS = {1: "--page-sheets", 2: "--page-images", 3: "--page"}


def sample(worker, reference, size, mode, offset, accented):
    html = document(size * 1024)
    if accented:
        # Same byte length. A non-ASCII word exercises the mixed measurement path.
        html = html.replace(b"value", "café".encode())
    if len(html) != size * 1024:
        raise ValueError("wrong input length")
    side = 2048 if offset else None
    data = packet(html, mode, offset, side or 1024, side or 1800, sheet().encode())
    flag = FLAGS[mode]
    # This Python process launches exactly one worker before reading rusage.
    # Peak RSS in particular cannot be differenced across successive children.
    start = time.monotonic()
    try:
        child = subprocess.run([worker, "1", "1", "3", flag], input=data, env={},
                               capture_output=True, timeout=5)
    except subprocess.TimeoutExpired:
        child = None
    wall = time.monotonic() - start
    usage = resource.getrusage(resource.RUSAGE_CHILDREN)
    peak = usage.ru_maxrss * (1 if sys.platform == "darwin" else 1024)
    cpu = usage.ru_utime + usage.ru_stime
    fuel, memory, outcome = "-", "-", "timeout"
    if child is not None:
        outcome = "failed"
        if child.stderr:
            fuel, memory, exhausted = child.stderr.decode().strip().split()
            if exhausted == "true" and child.returncode != 0 and not child.stdout:
                outcome = "fuel"
            elif child.returncode == 0 and exhausted == "false":
                # Compare every byte after recording costs. A valid failure
                # reply or a successful exit alone cannot qualify a size.
                expected = subprocess.run([reference, flag], input=data, env={},
                                          capture_output=True, check=True).stdout
                if child.stdout != expected or expected[:4] != b"BE\x04" + bytes([mode + 3]):
                    raise ValueError("wrong guest reply")
                outcome = "match"
    if not (0 < cpu <= 3 and wall <= 5 and 0 < peak <= 256 << 20):
        outcome = "budget"
    print(f"{size},{mode},{offset},{accented},{fuel},{memory},{cpu:.6f},{wall:.6f},{peak},{outcome}")


def study():
    parser = argparse.ArgumentParser()
    parser.add_argument("worker")
    parser.add_argument("reference")
    parser.add_argument("--runs", type=int, default=2)
    args = parser.parse_args()
    if args.runs < 1:
        parser.error("need at least one pass")
    print("KiB,mode,offset,accented,fuel,linear_bytes,cpu_s,wall_s,peak_bytes,outcome", flush=True)
    cases = [(size, mode, 0, 0) for size in (16, 64, 128, 256, 512) for mode in FLAGS]
    cases += [(size, 3, 2048, accent) for size in (16, 64, 128) for accent in (0, 1)]
    for repeat in range(args.runs):
        # Reverse the order on alternate passes to expose warm-cache effects.
        for case in reversed(cases) if repeat % 2 else cases:
            subprocess.run([sys.executable, "-B", __file__, "sample", args.worker,
                            args.reference, *map(str, case)], check=True)


if __name__ == "__main__":
    if sys.argv[1:2] == ["sample"]:
        sample(sys.argv[2], sys.argv[3], *map(int, sys.argv[4:]))
    else:
        study()
