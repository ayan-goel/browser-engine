"""Check what each signed case reported. Order and every field must match."""
REFUSED = "-67050"  # errSecCSReqFailed, the only accepted identity mismatch
CPU, PEAK = 3_000_000, 256 << 20
# name, identity, receipt, receipt names the child, request sent, frame shown
# Receipts are 1 complete, 2 stopped, 3 failed, 5 untrusted, 6 unconfirmed.
RASTER = (
    ("complete", "0", "1", 1, 1, 1),
    ("wrong-hash", REFUSED, "5", 0, 0, 0),
    ("wrong-identifier", REFUSED, "5", 0, 0, 0),
    ("wrong-team", REFUSED, "5", 0, 0, 0),
    ("adhoc-control", "0", "1", 1, 1, 1),
    ("foreign-team", REFUSED, "5", 0, 0, 0),
    ("gone", None, "5", 0, 0, 0),
    # The right image that ran early still received nothing before the check.
    ("early-resume", "0", "1", 1, 1, 1),
    ("swapped-resume", REFUSED, "5", 0, 0, 0),
    ("left-while-held", "0", "2", 1, 0, 0),
    ("late-while-held", "0", "3", 1, 0, 0),
    ("early-exit", "0", "3", 1, None, 0),
    ("stale", "0", "3", 1, 1, 0),
    ("resist", "0", "2", 1, 1, 0),
    ("cpu", "0", "6", 1, 1, 0),
    ("memory", "0", "6", 1, 1, 0),
    ("fork", "0", "6", 1, None, 0),
    ("exec", "0", "6", 1, None, 0),
    ("recovered", "0", "1", 1, 1, 1),
)
# name, identity, page, part, close, ending, next tab
KILLED = "signal 9"
BROKER = (
    ("complete", "0", "ok", "ok", "ok", KILLED, "ok"),
    ("wrong-hash", REFUSED, "untrusted", "none", "ok", KILLED, "untrusted"),
    ("wrong-identifier", REFUSED, "untrusted", "none", "ok", KILLED, "untrusted"),
    ("wrong-team", REFUSED, "untrusted", "none", "ok", KILLED, "untrusted"),
    ("adhoc-control", "0", "ok", "none", "ok", KILLED, "ok"),
    ("foreign-team", REFUSED, "untrusted", "none", "ok", KILLED, "untrusted"),
    ("gone", None, "cleanup-exit", "none", "ok", KILLED, "untrusted"),
    ("early-resume", "0", "ok", "none", "ok", KILLED, "ok"),
    ("swapped-resume", REFUSED, "untrusted", "none", "ok", KILLED, "untrusted"),
    ("probe-control", "0", "ok", "none", "ok", KILLED, "ok"),
    ("probe-resume", REFUSED, "untrusted", "none", "ok", KILLED, "untrusted"),
    ("early-exit", "0", "ok", "cleanup-exit", "ok", "exit 7", "untrusted"),
    ("stale", "0", "ok", "stale", "ok", KILLED, "ok"),
    ("resist", "0", "ok", "cancelled", "ok", KILLED, "ok"),
    ("cpu", "0", "ok", "cleanup-excess", "ok", None, "untrusted"),
    ("memory", "0", "ok", "cleanup-excess", "ok", "exit 1", "untrusted"),
    ("recovered", "0", "ok", "ok", "ok", KILLED, "ok"),
)
# A child that never ran may have been charged no time.
HELD = {"wrong-hash", "wrong-identifier", "wrong-team", "foreign-team", "gone"}


def fail(line):
    raise ValueError(f"Unexpected receipt: {line}")


def identity(line, status, expected):
    # A vanished process may report several lookup errors, never success.
    if status == "0" if expected is None else status != expected:
        fail(line)


def raster(lines):
    if len(lines) != len(RASTER):
        raise ValueError("Incomplete or extra renderer cases")
    for line, (name, status, receipt, named, sent, shown) in zip(lines, RASTER):
        fields = line.split()
        if len(fields) != 8 or fields[:2] != ["raster", name]:
            fail(line)
        identity(line, fields[2], status)
        flags = [field == "true" for field in fields[4:]]
        if fields[3] != receipt or flags[0] != named or flags[2] != shown or not flags[3]:
            fail(line)
        # Faults that end the worker early race with the request itself.
        if sent is not None and flags[1] != sent:
            fail(line)


def usage(line, name, cpu, peak):
    floor = 0 if name in HELD else 1
    cpu, peak = int(cpu), int(peak)
    if cpu < floor or peak < floor:
        fail(line)
    if (cpu > CPU) != (name == "cpu") or (peak > PEAK) != (name == "memory"):
        fail(line)


def broker(lines):
    if len(lines) != len(BROKER):
        raise ValueError("Incomplete or extra broker cases")
    for line, (name, status, page, part, close, ending, after) in zip(lines, BROKER):
        fields = line.split()
        if len(fields) != 12 or fields[:2] != ["broker", name]:
            fail(line)
        identity(line, fields[2], status)
        if fields[3:6] != [page, part, close] or fields[10:] != [after, "false"]:
            fail(line)
        if ending is not None and " ".join(fields[6:8]) != ending or fields[6] == "none":
            fail(line)
        usage(line, name, *fields[8:10])


def swap(role, line):
    fields = line.split()
    identity(line, fields[2], None)
    if role == "raster":
        good = fields == ["raster", "swap", fields[2], "5", "false", "false"]
    else:
        good = fields[:2] + fields[3:6] == ["broker", "swap", "untrusted", "signal", "9"]
    if not good:
        fail(line)


def storm(lines):
    documents, pages = lines
    fields = documents.split()
    if fields[:5] != ["storm", "broker", "24", "6", "8"]:
        fail(documents)
    if not 0 < int(fields[5]) <= 30 * CPU or not 0 < int(fields[6]) <= PEAK:
        fail(documents)
    if pages != "storm raster 20 4 2 true 0":
        fail(pages)
