"""Observe signed fixture runs on macOS. Prints counts and nothing else."""
import os
import pathlib
import struct
import subprocess
import sys
import tempfile

NAMES = ("sockets", "sends", "messages", "files", "shared", "children", "writes", "bytes",
         "open_sockets", "kernel_messages", "kernel_calls", "disk", "logical", "footprint")
FRAME = 320 * 100 * 4
HEADER = struct.Struct("<4sIIBBBB")
# Nothing in this list may move for any fixture. The kernel's own message
# and system call totals include memory management and are compared below.
ZERO = ("sockets", "sends", "messages", "files", "shared", "children",
        "open_sockets", "disk", "logical")

app, control, library = map(pathlib.Path, sys.argv[1:])
worker = app / "Contents/MacOS/script-worker"
inside = app / "Contents/Frameworks/observe.dylib"


def observe(command, inserted, given=b"", expected=0):
    read, write = os.pipe()

    def place():
        # The library reports on descriptor 3 and nothing else is inherited.
        os.dup2(write, 3)

    child = subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                             stderr=subprocess.PIPE, cwd="/", preexec_fn=place, pass_fds=(3,),
                             env={"DYLD_INSERT_LIBRARIES": str(inserted)})
    os.close(write)
    try:
        output, errors = child.communicate(given, timeout=5)
    except subprocess.TimeoutExpired:
        child.kill()
        child.wait()
        raise SystemExit("observed run timed out") from None
    with os.fdopen(read, "rb") as report:
        record = report.read()
    if child.returncode != expected or errors or len(record) != len(NAMES) * 8:
        raise SystemExit(f"observed run failed: {child.returncode}, {len(record)}")
    return dict(zip(NAMES, struct.unpack(f"<{len(NAMES)}Q", record))), output


def request(document, *actions):
    return b"".join(HEADER.pack(b"BSS1", document, number, action, 0, 0, 0)
                    for number, action in enumerate(actions, 1))


def replies(output):
    """Account for every byte, so nothing beside the fixed reply can hide."""
    found = []
    while output:
        magic, document, operation, phase, flags, posted, reads = HEADER.unpack_from(output)
        size = HEADER.size + (FRAME if flags & 2 else 0)
        if magic != b"BSS1" or phase != 2 or len(output) < size:
            raise SystemExit("unexpected worker output")
        found.append((document, operation, flags, posted, reads))
        output = output[size:]
    return found


# Any network import in the ordinary worker would need its own explanation.
imports = subprocess.run(["nm", "-u", worker], check=True, capture_output=True, text=True).stdout.split()
network = {"_socket", "_connect", "_bind", "_listen", "_accept", "_send", "_sendto", "_sendmsg",
           "_getaddrinfo", "_xpc_connection_create", "_bootstrap_look_up", "_shm_open"}
if network & set(imports):
    raise SystemExit(f"unexpected imports: {sorted(network & set(imports))}")
print(f"imports: 0 of {len(imports)} open a network or service connection")

with tempfile.TemporaryDirectory(prefix="be-observe.") as scratch:
    idle, _ = observe([control, "none", "-"], library)
    if any(idle[name] for name in ZERO):
        raise SystemExit("idle control is not silent")
    for case, moved in (("socket", ("sockets", "sends", "open_sockets")),
                        ("file", ("files", "writes", "logical")),
                        ("message", ("messages",)), ("shared", ("shared",)), ("child", ("children",))):
        seen, _ = observe([control, case, f"{scratch}/file"], library)
        if not all(seen[name] for name in moved):
            raise SystemExit(f"{case} control was not counted")
        if case == "message" and seen["kernel_messages"] <= idle["kernel_messages"]:
            raise SystemExit("kernel message control was not counted")
        print(f"control {case}: " + ", ".join(f"{name} {seen[name]}" for name in moved))

for case, status in (("form-reopen", 0), ("forms", 0), ("form-mismatch", 15), ("form-bounds", 0),
                     ("form-lines", 0), ("fetch", 0), ("denied", 0), ("timer-control", 0),
                     ("replacement", 0), ("mdn-prevent-default", 0), ("mdn-delegation", 0),
                     ("dom-actions", 0), ("dom-lists", 0), ("key-events", 0),
                     ("timer-turns", 0), ("reading-queue", 0)):
    seen, output = observe([worker, case], inside, expected=status)
    if output or any(seen[name] for name in (*ZERO, "writes", "bytes")):
        raise SystemExit(f"{case} transferred data: {seen}")
    print(f"{case}: zero transfers, kernel messages {seen['kernel_messages']},"
          f" system calls {seen['kernel_calls']}, peak {seen['footprint'] >> 10} KiB")

totals = set()
# Compare a session that submits twice with one that only takes an idle
# turn. Both must write exactly their replies. A replacement process then
# stands for reload, Back and recovery, and must report no submission.
for name, actions, posted in (("submitted", (1, 2), 2), ("reopened", (1, 3), 0)):
    seen, output = observe([worker, "session", "forms"], inside, request(1, *actions))
    expected = [(1, 1, 3, 0, 0), (1, 2, 1 if posted else 0, posted, 0)]
    if replies(output) != expected or seen["bytes"] != len(output):
        raise SystemExit(f"{name} session wrote more than its replies")
    if any(seen[key] for key in ZERO):
        raise SystemExit(f"{name} session transferred data: {seen}")
    totals.add(seen["kernel_messages"])
    print(f"session {name}: {posted} held in memory, {seen['bytes']} reply bytes, zero other transfers,"
          f" kernel messages {seen['kernel_messages']}")
if totals != {idle["kernel_messages"]}:
    raise SystemExit("a session sent more kernel messages than an idle program")

# Two rapid clicks must cancel the first preview. Require the idle turns
# to return headers only, and account for every byte on the observed pipe.
actions = (1, 2, 2, 3, 3, 2, 3, 2, 3, 3)
flags = (3, 3, 3, 3, 0, 3, 3, 3, 3, 0)
seen, output = observe([worker, "session", "catalog"], inside, request(1, *actions))
expected = [(1, number, flag, 0, 0) for number, flag in enumerate(flags, 1)]
if replies(output) != expected or seen["bytes"] != len(output) or any(seen[key] for key in ZERO):
    raise SystemExit(f"unexpected catalog session transfers: {seen}")
print(f"session catalog: {seen['bytes']} reply bytes, zero other transfers")
