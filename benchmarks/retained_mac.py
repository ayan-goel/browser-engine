"""Capture pinned retained viewport timings or allocations on Apple Silicon."""
from datetime import datetime, timezone
from hashlib import sha256
import os
import platform
import re
import subprocess
import sys

from native import MANIFEST, WORK, current, require
from viewport import output
import viewport
import viewport_alloc

# Staging a verified source archive needs no Git history on the test host.
# Bind the reported commit to its original full tree, including the fixtures.
SOURCES = {
    "ea12c64c5226166cf83a99ac77df02bc6e388f13": "d9835dd36f5023580d8fc6ed3eb3091d20cc4d5e",
    "aad62db8c1eaf58f515d7fe2b5b7893a10994452": "ae8c64b5ac69e375698bf1c445f9525510a76d66",
}


def source():
    revision = SOURCES.get(output("git", "write-tree"))
    require(revision and not output("git", "ls-files", "--others", "--exclude-standard"), "source")
    subprocess.run(["git", "diff", "--quiet"], check=True)
    output("shasum", "-a", "256", "-s", "-c", str(MANIFEST))
    return revision


def timed(case):
    # The resident high-water mark covers the whole child, including
    # warm-ups, validation, reference scenes, output and teardown.
    run = subprocess.run(["/usr/bin/time", "-l", "target/release/examples/viewport", case],
                         capture_output=True, text=True, timeout=240, check=True)
    peak, = re.findall(r"^\s*(\d+)\s+maximum resident set size$", run.stderr, re.M)
    (user, system), = re.findall(r"^\s*[\d.]+ real\s+([\d.]+) user\s+([\d.]+) sys\s*$",
                                run.stderr, re.M)
    return run.stdout + f"# case={case} peak_rss_bytes={peak} user_s={user} system_s={system}\n"


def capture(example):
    require(platform.system() == "Darwin" and platform.machine() == "arm64", "platform")
    require(example in ("viewport", "viewport-alloc"), "example")
    os.environ.update(LC_ALL="C", CARGO_INCREMENTAL="0")
    revision = source()
    for action in ("test", "build"):
        subprocess.run(["cargo", action, "--offline", "--release", "--locked", "-j1", "-p",
                        "engine", "--target-dir", "target", "--example", example], check=True,
                       stdout=sys.stderr)
    timing = example == "viewport"
    reader = viewport if timing else viewport_alloc
    power = re.search(r"\blowpowermode\s+([01])\b", output("pmset", "-g"))
    mode = power[1] if power else "unknown"
    processor = output("sysctl", "-n", "machdep.cpu.brand_string")
    stamp = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    header = [
        f"# revision={revision} tree=clean utc={stamp}",
        f"# Darwin arm64 macOS={output('sw_vers', '-productVersion')} cpu={processor} low_power={mode}",
        f"# profile=release jobs=1 {output('rustc', '-V')} {output('cargo', '-V')}",
        "# manifest_sha256=" + sha256(MANIFEST.read_bytes()).hexdigest(),
    ]
    if timing:
        # The viewport replay expects the profile immediately before rustc.
        header[2] = header[2].replace("# profile=release jobs=1", "# jobs=1 profile=release")
        header.append(f"# start_load_1m={os.getloadavg()[0]:.2f}")
    header.append(reader.COLUMNS)
    body = "".join(timed(case) if timing else output("target/release/examples/viewport-alloc", case) + "\n"
                   for case in WORK)
    end = f"# end_load_1m={os.getloadavg()[0]:.2f}\n" if timing else ""
    report = "\n".join(header) + "\n" + body + end + "# complete\n"
    require(source() == revision, "tree changed")
    current(report)
    reader.parse(report)
    sys.stdout.write(report)


if __name__ == "__main__":
    capture(*sys.argv[1:])
