"""Run the shared service load and sample every process of this one bundle."""
import subprocess
import time

RECEIPT = "Eight tabs kept separate pages through a stop, a full origin, five refusals and recovery\n"
PEAK = 256 << 20


def parse(app, text):
    # Only this private bundle's own processes match its unique path. Its
    # workers report a bare name, so find them by their parent instead.
    rows = [row.split(None, 4) for row in text.splitlines()]
    rows = [row for row in rows if len(row) == 5 and not row[2].startswith("Z")]
    owners = {pid for pid, _, _, _, name in rows if name.startswith(str(app) + "/")}
    return [(name.rsplit("/", 1)[-1], int(rss) << 10) for pid, parent, _, rss, name in rows
            if pid in owners or parent in owners]


def sample(app):
    # Without ww a long path is cut to 80 columns when no terminal is attached.
    return parse(app, subprocess.check_output(["ps", "-axwwo", "pid=,ppid=,stat=,rss=,comm="],
                                              text=True))


def judge(code, output, samples):
    if code != 0 or output != RECEIPT:
        raise ValueError("Missing load receipt")
    children = [[rss for name, rss in one if name in ("Raster", "Controlled")] for one in samples]
    # One origin admits eight documents. The renderer service is serial.
    documents = max((sum(name == "Controlled" for name, _ in one) for one in samples), default=0)
    pages = max((sum(name == "Raster" for name, _ in one) for one in samples), default=0)
    if documents != 8 or pages != 1:
        raise ValueError(f"Unexpected worker counts {documents} and {pages}")
    if max(rss for one in children for rss in one) > PEAK:
        raise ValueError("A worker passed its memory ceiling")
    return max(sum(rss for _, rss in one) for one in samples)


def check(app):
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
    total = judge(process.returncode, output, samples)
    return output + f"Sampled at most {total >> 20} MiB across the app, both services and all workers"
