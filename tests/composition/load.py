"""Judge the shared service load by what each launch owner counted itself."""
import re
import subprocess
import time

RECEIPT = "Eight tabs kept separate pages through a stop, a full origin, five refusals and recovery\n"
COUNTS = re.compile(r"Launch owners counted renderer (\d+) (\d+) (\d+) and broker (\d+) (\d+) (\d+)\n")
# Workers started, confirmed gone and alive at most. The renderer service is
# serial and draws 96 pages and one stopped page. One origin admits eight of
# the ten documents at a time.
EXPECTED = (97, 97, 1, 10, 10, 8)
PEAK = 256 << 20


def parse(app, text):
    # Only this private bundle's own processes match its unique path. Its
    # workers report a bare name, so find them by their parent instead. A
    # worker that ends while ps still reads it is listed as "(Raster)".
    rows = [row.split(None, 4) for row in text.splitlines()]
    rows = [row for row in rows if len(row) == 5 and not row[2].startswith("Z")
            and row[4] != "<defunct>"]
    owners = {pid for pid, _, _, _, name in rows if name.startswith(str(app) + "/")}
    return [(name.rsplit("/", 1)[-1].strip("()"), int(rss) << 10)
            for pid, parent, _, rss, name in rows if pid in owners or parent in owners]


def sample(app):
    # Without ww a long path is cut to 80 columns when no terminal is attached.
    return parse(app, subprocess.check_output(["ps", "-axwwo", "pid=,ppid=,stat=,rss=,comm="],
                                              text=True))


def judge(code, output, counted):
    if code != 0 or not output.startswith(RECEIPT):
        raise ValueError("Missing load receipt")
    rest = output[len(RECEIPT):]
    if not counted:
        if rest:
            raise ValueError("Unexpected output from the ordinary build")
        return
    match = COUNTS.fullmatch(rest)
    if match is None or tuple(map(int, match.groups())) != EXPECTED:
        raise ValueError(f"Unexpected launch counts {rest.strip()}")


def cross_check(samples):
    # A listing can miss a short-lived worker, so seeing too few proves
    # nothing and is only reported. Seeing too many is always a failure.
    seen = {}
    for role, limit in (("Controlled", 8), ("Raster", 1)):
        counts = [sum(name == role for name, _ in one) for one in samples]
        if max(counts, default=0) > limit:
            raise ValueError(f"More than {limit} {role} workers at once")
        seen[role] = (max(counts, default=0), sum(count > 0 for count in counts))
    names = {name for one in samples for name, _ in one}
    if names - {"Browser", "Launcher", "Broker", "Raster", "Controlled"}:
        raise ValueError("Unexpected process")
    if any(rss > PEAK for one in samples for name, rss in one if name in seen):
        raise ValueError("A worker passed its memory ceiling")
    parts = [f"{most} {role} at most in {times}" for role, (most, times) in seen.items()]
    return f"Cross-check of {len(samples)} listings saw {' and '.join(parts)}"


def check(app, counted):
    samples = []
    with subprocess.Popen([app / "Contents/MacOS/Browser", "load"], cwd="/", env={}, text=True,
                          stdin=subprocess.DEVNULL, stdout=subprocess.PIPE) as process:
        end = time.monotonic() + 90
        while process.poll() is None:
            if time.monotonic() > end:
                process.kill()
                raise ValueError("Load did not finish")
            samples.append(sample(app))
            time.sleep(0.02)
        output = process.stdout.read()
    judge(process.returncode, output, counted)
    return output + cross_check(samples)
