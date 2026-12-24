"""Drive the signed study. It signals only processes that it started."""
import os
from pathlib import Path
import select
import shutil
import signal
import subprocess
import sys
import time

import check


def app(mac, mode, **options):
    return subprocess.Popen([mac / "Verified", mode], cwd="/", env={}, stdout=subprocess.PIPE,
                            text=True, **{"stdin": subprocess.DEVNULL, **options})


def finish(process, limit=60):
    output, _ = process.communicate(timeout=limit)
    print(output, end="", flush=True)
    if process.returncode:
        raise SystemExit(f"{process.args[1]} ended with {process.returncode}")
    return output.splitlines()


def swaps(mac, role, tool):
    # A rename gives the path a new file. Writing in place would instead
    # damage pages of an image that is already mapped.
    def place(name):
        staged = mac / "staged"
        shutil.copy2(mac / name, staged)
        os.replace(staged, mac / tool)

    genuine = mac.parent / "genuine"
    shutil.copy2(mac / tool, genuine)
    for before, after in ((True, False), (True, True), (False, True)):
        # Replaced before launch, replaced then restored, or replaced under
        # an approved worker. All three must refuse without sending a page.
        process = app(mac, "swap-" + role, stdin=subprocess.PIPE)
        for step in ("checked", "launched"):
            if process.stdout.readline() != step + "\n":
                raise SystemExit(f"swap-{role} did not reach {step}")
            if step == "checked" and before:
                place("Other" + tool)
            if step == "launched" and after:
                if before:
                    os.replace(genuine, mac / tool)
                    shutil.copy2(mac / tool, genuine)
                else:
                    place("Other" + tool)
            process.stdin.write("go\n")
            process.stdin.flush()
        line = process.stdout.read().strip()
        if process.wait(10):
            raise SystemExit(f"swap-{role} failed")
        print(f"{line} before {before} after {after}")
        check.swap(role, line)
        shutil.copy2(genuine, mac / "staged")
        os.replace(mac / "staged", mac / tool)
    genuine.unlink()


def children(parent):
    rows = subprocess.check_output(["ps", "-axo", "pid=,ppid=,stat=,rss="], text=True).splitlines()
    return [(int(pid), stat, int(rss)) for pid, ppid, stat, rss in map(str.split, rows)
            if int(ppid) == parent]


def busy(process):
    line = process.stdout.readline().split()
    if line[:1] != ["busy"]:
        raise SystemExit(f"{process.args[1]} did not reach its worker")
    (pid, _, _), = children(process.pid)
    if len(line) == 2 and int(line[1]) != pid:
        raise SystemExit("Another worker is running")
    # Register before the kill. NOTE_EXIT names this process even though the
    # harness is not its parent.
    queue = select.kqueue()
    queue.control([select.kevent(pid, select.KQ_FILTER_PROC, select.KQ_EV_ADD,
                                 select.KQ_NOTE_EXIT)], 0)
    return pid, queue


def caller(mac):
    # A separate process is the lease's sole writer. SIGKILL gives it no
    # chance to cancel, flush or close anything itself.
    reader, writer = os.pipe()
    holder = subprocess.Popen(["/bin/sleep", "30"], stdout=writer, stdin=subprocess.DEVNULL)
    os.close(writer)
    process = app(mac, "caller", stdin=reader)
    os.close(reader)
    _, queue = busy(process)
    begin = time.monotonic()
    holder.kill()
    if not queue.control(None, 1, 2):
        raise SystemExit("The worker outlived its caller")
    gone = (time.monotonic() - begin) * 1000
    holder.wait()
    if finish(process) != ["caller-loss 2 true"]:
        raise SystemExit("Caller loss was not confirmed")
    print(f"caller-loss worker gone after {gone:.1f} ms")


def orphan(mac, name):
    process = app(mac, "orphan-" + name)
    pid, queue = busy(process)
    begin = time.monotonic()
    process.send_signal(signal.SIGKILL)
    process.wait(5)
    if queue.control(None, 1, 2):
        gone = (time.monotonic() - begin) * 1000
        print(f"parent-loss {name} gone after {gone:.1f} ms, no status or usage")
        return
    # The number still names this child, which never exited. Clean it up.
    state = subprocess.check_output(["ps", "-o", "stat=", "-p", str(pid)], text=True).strip()
    os.kill(pid, signal.SIGKILL)
    if not queue.control(None, 1, 2):
        raise SystemExit("Could not end an orphan")
    raise SystemExit(f"{name} survived its parent in state {state}")


def storm(mac):
    process = app(mac, "storm")
    most = heaviest = 0
    while process.poll() is None:
        live = [rss for _, stat, rss in children(process.pid) if not stat.startswith("Z")]
        most, heaviest = max(most, len(live)), max(heaviest, sum(live))
        time.sleep(0.02)
    check.storm(finish(process))
    # Sixteen documents, four pages and the two offenders at the very most.
    if not 16 <= most <= 22:
        raise SystemExit(f"Unexpected worker count {most}")
    print(f"storm sampled {most} workers and {heaviest // 1024} MiB of resident memory together")


def main(mac):
    # The two case lists share nothing but the signed files they read.
    lists = [app(mac, role) for role in ("raster", "broker")]
    receipts = [finish(process, 90) for process in lists]
    check.raster(receipts[0])
    check.broker(receipts[1])
    swaps(mac, "raster", "Raster")
    swaps(mac, "broker", "Controlled")
    caller(mac)
    for role in ("raster", "broker"):
        for state in ("held", "idle", "busy"):
            orphan(mac, f"{role}-{state}")
    storm(mac)
    finish(app(mac, "latency"))
    print("Verified launch study passed")


if __name__ == "__main__":
    main(Path(sys.argv[1]))
