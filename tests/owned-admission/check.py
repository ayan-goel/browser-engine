"""Check one complete set of offscreen receipts without retaining challenges."""
import sys

# Each letter is a child observation before any page read. The last
# letter in a refused trial is also its terminal observation.
EXPECTED = {
    "early": "HE",
    "partial-job": "HD",
    "wrong-role": "HE",
    "wrong-hash": "HE",
    "stale": "HD",
    "foreign": "HD",
    "malformed": "HD",
    "truncated": "HD",
    "late": "HL",
    "repeat": "HGD",
    "revoke": "HGR",
    "timeout": "HGT",
    "release": "HGY",
}


def verify(lines):
    for (case, events), line in zip(EXPECTED.items(), lines, strict=True):
        name, status, trace, early, reads, writes, received, exit_code, cpu, peak = line.split()
        validation = "-67050" if case.startswith("wrong-") else "0"
        if case == "early":
            validation = "none"
        if (name, status, trace, early) != (case, validation, events, "0"):
            raise ValueError(f"unexpected admission evidence for {case}")
        count = "1" if case == "release" else "0"
        if (reads, writes, received, exit_code) != (count, count, count, "0"):
            raise ValueError(f"unexpected page transfer or exit for {case}")
        if not (0 < int(cpu) <= 3_000_000 and 0 < int(peak) <= 256 * 1024**2):
            raise ValueError(f"invalid per-child usage for {case}")


if __name__ == "__main__":
    verify(sys.stdin)
