"""Check that missing, reordered or relaxed evidence cannot pass."""
import check


def refuses(function, *args):
    try:
        function(*args)
    except ValueError:
        return
    raise AssertionError(f"{function.__name__} accepted {args}")


def line(expected):
    name, identity, marks, *flags, ending = expected
    grace = 251 if name == "resist" else 0
    status = 100001 if identity is None else identity
    return f"{name} {status} {marks} {' '.join(map(str, flags))} {ending} {grace} 900 1000000"


good = [line(row) for row in check.CASES]
check.cases(good)
refuses(check.cases, good[:-1])
refuses(check.cases, good + good[-1:])
refuses(check.cases, good[1:] + good[:1])
for index, row in enumerate(check.CASES):
    fields = good[index].split()
    # Each of the first eight fields and the usage must matter in every case.
    for place in [*range(1, 8), 9, 10]:
        changed = fields.copy()
        changed[place] = "-1" if place > 8 else "0" if changed[place] != "0" else "5"
        refuses(check.case, " ".join(changed), row)

refused = sum(n - 4 for n in range(4, 65, 4))
check.storm(f"storm 64 4 {refused} 48 1 0 900")
for bad in ("63 4 480 48 1 0", "64 5 480 48 1 0", "64 4 479 48 1 0", "64 4 480 47 1 0",
            "64 4 480 48 0 0", "64 4 480 48 1 1"):
    refuses(check.storm, f"storm {bad} 900")
check.reuse("reuse 110000 0 3 1 1")
for bad in ("110000 1 3 1 1", "110000 0 0 1 1", "110000 0 3 0 1", "110000 0 3 1 0", "10 0 3 1 1"):
    refuses(check.reuse, "reuse " + bad)

pairs = ["contract 30 20", "plain 10 0"] * 300
rows = check.latency(pairs + ["static 5 0"] * 2)
assert rows["added"] == (20, 20, 20) and rows["confirm"] == (20, 20, 20)
refuses(check.latency, pairs[1:] + ["static 5 0"] * 2)
print("Worker contract evidence checks passed")
