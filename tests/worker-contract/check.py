"""Check what each fixture reported. No receipt here can come from a timeout."""
from statistics import median, quantiles

REFUSED = -67050  # errSecCSReqFailed, the only accepted identity mismatch
# name, identity, markers seen, confirmed, released, published, ending
CASES = (
    ("complete", 0, "W", 1, 1, 1, "exit 0"),
    ("wrong-hash", REFUSED, "-", 0, 0, 0, "signal 9"),
    ("wrong-team", REFUSED, "-", 0, 0, 0, "signal 9"),
    ("loose-control", 0, "L", 1, 1, 1, "exit 0"),
    ("foreign-team", REFUSED, "-", 0, 0, 0, "signal 9"),
    ("gone", None, "-", 0, 0, 0, "signal 9"),
    ("early-exit", 0, "-", 1, 0, 0, "exit 7"),
    ("early-resume", 0, "W", 0, 0, 0, "signal 9"),
    ("swapped-resume", REFUSED, "O", 0, 0, 0, "signal 9"),
    ("exec", 0, "WO", 1, 0, 0, "signal 9"),
    ("fork", 0, "W", 1, 0, 0, "signal 9"),
    ("resist", 0, "WB", 1, 1, 0, "signal 9"),
    ("stale", 0, "W", 1, 1, 0, "signal 9"),
    ("late", 0, "W", 1, 1, 0, "signal 9"),
    ("recovered", 0, "W", 1, 1, 1, "exit 0"),
)
SILENT = {"wrong-hash", "wrong-team", "foreign-team", "gone", "swap-before", "swap-back"}


def case(line, expected):
    name, identity, marks, confirmed, released, published, ending = expected
    fields = line.split()
    if len(fields) != 11 or fields[0] != name:
        raise ValueError(f"Missing receipt for {name}")
    status = int(fields[1])
    # A vanished process may report several lookup errors, never success.
    if status != identity if identity is not None else status == 0:
        raise ValueError(f"Unexpected identity result {status} for {name}")
    if fields[2:8] != [marks, str(confirmed), str(released), str(published), *ending.split()]:
        raise ValueError(f"Unexpected outcome for {name}: {' '.join(fields[2:8])}")
    grace, cpu, peak = map(int, fields[8:])
    if (grace >= 250) != (name == "resist") or grace > 5000:
        raise ValueError(f"Unexpected grace for {name}")
    # A child that was never resumed may legitimately have used no CPU.
    floor = 0 if name in SILENT else 1
    if not floor <= cpu <= 3_000_000 or not floor <= peak <= 256 << 20:
        raise ValueError(f"Missing usage for {name}")


def cases(lines):
    if len(lines) != len(CASES):
        raise ValueError("Incomplete or extra cases")
    for line, expected in zip(lines, CASES):
        case(line, expected)


def storm(line):
    name, done, peak, refused, crossed, childless, leaked, _ = line.split()
    # 16 rounds of four ask for 64, 60 and so on. All but four are refused.
    if (name, done, peak, childless, leaked) != ("storm", "64", "4", "1", "0"):
        raise ValueError("Storm left work, children or descriptors")
    if int(refused) != sum(n - 4 for n in range(4, 65, 4)) or int(crossed) != 48:
        raise ValueError("Storm admission or reply ownership changed")


def reuse(line):
    name, forks, collisions, reissued, own, disarmed = line.split()
    if (name, collisions, own, disarmed) != ("reuse", "0", "1", "1"):
        raise ValueError("The reserved number was lost")
    # Without a reissued control the PID space never wrapped.
    if int(forks) < 1000 or int(reissued) < 1:
        raise ValueError("The PID space did not wrap")


def latency(lines, samples=300):
    kinds = {"contract": [], "plain": [], "static": []}
    held = []
    for line in lines:
        kind, total, confirmed = line.split()
        kinds[kind].append(int(total))
        if kind == "contract":
            held.append(int(confirmed))
    if len(kinds["contract"]) != samples or len(kinds["plain"]) != samples:
        raise ValueError("Incomplete latency pairs")
    added = [a - b for a, b in zip(kinds["contract"], kinds["plain"])]
    rows = {"confirm": held, **kinds, "added": added}
    # Median and p95 resist single scheduling stalls. The maximum still
    # shows them, because the 5 s deadline applies to every run.
    return {name: (round(median(row)), round(quantiles(row, n=20)[-1]), max(row))
            for name, row in rows.items()}
