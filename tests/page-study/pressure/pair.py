"""Coordinate two fixed signed clients over private inherited pipes."""
import os
import select
import subprocess
import sys
import time
from contextlib import ExitStack


def at_barrier(hosts, rows):
    # The two scans have been reaped, but both controlled workers must still
    # serve a sixth request on their original document pipes after release.
    ids = {pid for row in rows for pid in row}
    if (len(rows) != 2 or any(len(row) != 5 for row in rows)
            or [row[0] for row in rows] != hosts or len(ids) != 10 or min(ids) <= 0):
        raise ValueError("missing or repeated client, service or scan")
    return ids


def aggregate(rows, cancel, seen):
    # Recheck each signed verdict before summing. No idle sibling can
    # subsidize a missing charge or an over-budget page. See ADR 077.
    if len(rows) != 2:
        raise ValueError("incomplete pair")
    raster_ids = set(seen)
    for index, (pid, cpu, rss, heap, bulk, buffers) in enumerate(rows):
        stopped = index == 1 and cancel
        expected = (17_238, 33_185) if stopped else (14_772_066, 29_537_668)
        if (not 0 < cpu <= 3_000_000 or not 0 < rss <= 512 << 20
                or not 0 < heap <= 256 << 20 or (bulk, buffers) != expected):
            raise ValueError("invalid page accounting")
        if stopped and pid != 0:
            raise ValueError("cancelled client returned a raster")
        if not stopped and (pid <= 0 or pid in raster_ids):
            raise ValueError("unexpected raster process")
        raster_ids.add(pid)
    return tuple(map(sum, zip(*(row[1:] for row in rows))))


def receive(client, stage, deadline):
    # Bound even a partial line. One writer, no buffered read-ahead,
    # and the same watchdog for both clients and all barrier transitions.
    message = bytearray()
    while len(message) < 160:
        remaining = deadline - time.monotonic()
        if remaining <= 0 or not select.select([client.stdout], [], [], remaining)[0]:
            raise TimeoutError(stage)
        byte = os.read(client.stdout.fileno(), 1)
        if not byte:
            raise ValueError("premature client exit")
        if byte == b"\n":
            name, *fields = message.decode("ascii").split()
            if name != stage or not all(field.isdecimal() for field in fields):
                raise ValueError("unexpected client stage")
            return tuple(map(int, fields))
        message.extend(byte)
    raise ValueError("excess client output")


def exercise(paths, cancel):
    with ExitStack() as stack:
        clients = []
        # Keep teardown bounded even on a failed peer. Only these two
        # processes belong to the harness. XPC invalidation retires services.
        deadline = time.monotonic() + 5
        try:
            for path in paths:
                client = stack.enter_context(subprocess.Popen(
                    [path], stdin=subprocess.PIPE, stdout=subprocess.PIPE, bufsize=0))
                clients.append(client)
            ready = [receive(client, "ready", deadline) for client in clients]
            seen = at_barrier([client.pid for client in clients], ready)
            rows = [None, None]
            for i in [1, 0]:
                stopped = i == 1 and cancel
                clients[i].stdin.write(b"C" if stopped else b"F")
                clients[i].stdin.close()
                # Hold the sibling until cancellation has retired the other
                # document. In the full pair release both before collecting.
                if stopped:
                    rows[i] = receive(clients[i], "cancelled", deadline)
                    check_exit(clients[i], deadline)
            for i, client in enumerate(clients):
                if rows[i] is None:
                    rows[i] = receive(client, "complete", deadline)
                    check_exit(client, deadline)
            values = aggregate(rows, cancel, seen)
        finally:
            for client in clients:
                if client.poll() is None:
                    client.kill()
    label = "complete+cancelled" if cancel else "complete+complete"
    print(label, "ready", ready, "results", rows)
    print(label, "cpu_us=%d rss_B=%d heap_B=%d bulk_B=%d buffers_B=%d" % values)


def check_exit(client, deadline):
    status = client.wait(timeout=deadline - time.monotonic())
    remaining = deadline - time.monotonic()
    if remaining <= 0 or not select.select([client.stdout], [], [], remaining)[0]:
        raise TimeoutError("missing client EOF")
    if status or client.stdout.read(1):
        raise ValueError("failed client or surplus report")


if __name__ == "__main__":
    first, second = sys.argv[1:]
    for cancel in [False, True]:
        exercise([first, second], cancel)
    print("page-pressure-passed")
