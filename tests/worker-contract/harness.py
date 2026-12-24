"""Run the signed fixtures. This process only swaps files and kills processes it started."""
import os
from pathlib import Path
import select
import shutil
import signal
import subprocess
import sys
import time

import check

SWAPS = {
    # name: file before launch, file after launch, expected receipt
    "swap-before": ("Other", None, ("swap-before", check.REFUSED, "-", 0, 0, 0, "signal 9")),
    "swap-back": ("Other", "Worker", ("swap-back", None, "-", 0, 0, 0, "signal 9")),
}


def command(mac, mode):
    return [mac / "Contract", mode]


def run(mac, mode, limit):
    result = subprocess.run(command(mac, mode), cwd="/", env={}, stdin=subprocess.DEVNULL,
                            capture_output=True, text=True, timeout=limit)
    if result.returncode:
        raise SystemExit(f"{mode} failed with {result.returncode}\n{result.stdout}{result.stderr}")
    return result.stdout.splitlines()


def place(mac, copies, name):
    # A rename gives the path a new file. Writing in place would instead
    # damage pages of the image under test.
    staged = mac / "staged"
    shutil.copy2(copies / name, staged)
    os.replace(staged, mac / "Worker")


def swap(mac, copies, name, before, after):
    with subprocess.Popen(command(mac, name), cwd="/", env={}, stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE, text=True) as app:
        for step, image in (("checked", before), ("launched", after)):
            if app.stdout.readline() != step + "\n":
                raise SystemExit(f"{name} did not reach {step}")
            if image:
                place(mac, copies, image)
            app.stdin.write("go\n")
            app.stdin.flush()
        receipt = app.stdout.read().strip()
    place(mac, copies, "Worker")
    if app.returncode:
        raise SystemExit(f"{name} failed")
    return receipt


def swaps(mac, copies):
    for name, (before, after, expected) in SWAPS.items():
        receipt = swap(mac, copies, name, before, after)
        check.case(receipt, expected)
        print(receipt)
    # The approved image is running while its path names another file. The
    # identity result is recorded because either answer can be safe, but a
    # published reply must have come from the approved image.
    receipt = swap(mac, copies, "swap-after", None, "Other")
    fields = receipt.split()
    if fields[2] not in ("-", "W") or (fields[5] == "1") != (fields[1] == "0"):
        raise SystemExit(f"Unexpected outcome {receipt}")
    print(receipt)


def busy(app):
    word, pid = app.stdout.readline().split()
    if word != "busy" or int(pid) <= 1:
        raise SystemExit("Worker did not start")
    return int(pid)


def exits(pid):
    # Register before the kill. NOTE_EXIT names this process even though
    # the harness is not its parent.
    queue = select.kqueue()
    queue.control([select.kevent(pid, select.KQ_FILTER_PROC, select.KQ_EV_ADD,
                                 select.KQ_NOTE_EXIT)], 0)
    return queue


def caller(mac):
    reader, writer = os.pipe()
    # A separate process is the lease's sole writer. SIGKILL gives it no
    # chance to cancel, flush or close anything itself.
    holder = subprocess.Popen(["/bin/sleep", "30"], stdout=writer, stdin=subprocess.DEVNULL)
    os.close(writer)
    app = subprocess.Popen(command(mac, "caller"), cwd="/", env={}, stdin=reader,
                           stdout=subprocess.PIPE, text=True)
    os.close(reader)
    queue = exits(busy(app))
    begin = time.monotonic()
    holder.kill()
    if not queue.control(None, 1, 3):
        raise SystemExit("Worker outlived its caller")
    gone = (time.monotonic() - begin) * 1000
    holder.wait()
    receipt = app.stdout.read().strip()
    if app.wait(5) or not receipt.startswith("caller-loss 1 signal 9 "):
        raise SystemExit(f"Caller loss failed: {receipt}")
    print(f"{receipt} worker gone after {gone:.1f} ms")


def orphan(mac, mode, least, most):
    app = subprocess.Popen(command(mac, "orphan-" + mode), cwd="/", env={},
                           stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, text=True)
    queue = exits(busy(app))
    begin = time.monotonic()
    app.send_signal(signal.SIGKILL)
    app.wait(5)
    if not queue.control(None, 1, 8):
        raise SystemExit("Orphan is still running")
    gone = (time.monotonic() - begin) * 1000
    if not least <= gone <= most:
        raise SystemExit(f"Orphan {mode} ended after {gone:.1f} ms")
    print(f"owner-loss {mode} worker gone after {gone:.1f} ms without status or usage")


def main(mac):
    copies = mac.parents[2] / "copies"
    copies.mkdir()
    for name in ("Worker", "Other"):
        shutil.copy2(mac / name, copies / name)
    lines = run(mac, "cases", 60)
    print("\n".join(lines))
    check.cases(lines)
    swaps(mac, copies)
    caller(mac)
    orphan(mac, "i", 0, 1000)
    orphan(mac, "w", 0, 1000)
    # Control without the watcher thread. Only its own alarm ends it.
    orphan(mac, "b", 2000, 6000)
    line, = run(mac, "storm", 60)
    print(line)
    check.storm(line)
    line, = run(mac, "reuse", 170)
    print(line)
    check.reuse(line)
    for batch in range(3):
        for name, row in check.latency(run(mac, "latency", 120)).items():
            print(f"latency {batch + 1} {name} median {row[0]} p95 {row[1]} max {row[2]} us")
    print("Worker contract evaluation passed")


if __name__ == "__main__":
    main(Path(sys.argv[1]))
