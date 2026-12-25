"""Measure the pinned native engine on Apple Silicon from its checkout root."""
from datetime import datetime, timezone
from hashlib import sha256
import os
from pathlib import Path
import platform
import re
import subprocess
import sys

from native import MANIFEST, WORK, check_report, current

REVISION = "258b29dc6c6c9a90577195e3be196e5885a63ea9"
TREE = "dd2c574ca57f318c6e460c249e3f203d4b3ebe16"


def output(*command):
    return subprocess.check_output(command, text=True).strip()


def check_sources():
    # A staged copy has no history. Require the original Git tree and
    # matching working files before and after collecting timings.
    if output("git", "write-tree") != TREE or output("git", "ls-files", "--others", "--exclude-standard"):
        sys.exit("Use a clean, pinned baseline checkout")
    subprocess.run(["git", "diff", "--exit-code", "--quiet"], check=True)
    subprocess.run(["shasum", "-a", "256", "-s", "-c", "tests/fixtures/SHA256SUMS"], check=True)


def observation(case):
    # Measure a fresh process for each high-water mark. Darwin reports
    # bytes, whereas GNU time reports KiB. Keep units explicit until replay.
    result = subprocess.run(
        ["/usr/bin/time", "-l", "target/release/examples/offline", case, "3", "20"],
        capture_output=True, text=True, timeout=120, check=True,
    )
    peaks = re.findall(r"^\s*(\d+)\s+maximum resident set size$", result.stderr, re.M)
    cpu = re.findall(r"^\s*[\d.]+ real\s+([\d.]+) user\s+([\d.]+) sys\s*$", result.stderr, re.M)
    if len(peaks) != 1 or len(cpu) != 1:
        sys.exit("Missing or ambiguous process counters")
    user, system = cpu[0]
    return result.stdout + f"# case={case} peak_rss_bytes={peaks[0]} user_s={user} system_s={system}\n"


def capture():
    arch = platform.machine()
    if platform.system() != "Darwin" or arch != "arm64":
        sys.exit("Use an Apple Silicon Mac")
    os.environ.update(LC_ALL="C", CARGO_INCREMENTAL="0")
    check_sources()
    for action in ("test", "build"):
        subprocess.run(["cargo", action, "--locked", "--offline", "--release", "-j1",
                        "--target-dir", "target", "-p", "engine", "--example", "offline"],
                       check=True, stdout=sys.stderr)

    def hardware(name):
        return output("sysctl", "-n", name)

    power = re.search(r"\blowpowermode\s+([01])\b", output("pmset", "-g"))
    mode = power[1] if power else "unknown"
    stamp = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    header = [
        f"# revision={REVISION} tree=clean utc={stamp}",
        f"# os=Darwin {output('sw_vers', '-productVersion')} {arch} cpu_count={hardware('hw.ncpu')} locale=C",
        f"# cpu={hardware('machdep.cpu.brand_string')}",
        f"# memory_kib={int(hardware('hw.memsize')) // 1024}",
        "# affinity=unmeasured",
        f"# cpu0_governor=unavailable low_power={mode} profile=release toolchain={output('rustc', '-V')} {output('cargo', '-V')}",
        f"# manifest_sha256={sha256(MANIFEST.read_bytes()).hexdigest()}",
        "# viewport=1024x480 scale=1 resize_width=320 cache=fresh_document network_requests=0",
        f"# start_load_1m={os.getloadavg()[0]:.2f}",
    ]
    body = "".join(observation(case) for case in WORK)
    report = "\n".join(header) + f"\n{body}# end_load_1m={os.getloadavg()[0]:.2f}\n# complete\n"
    check_sources()
    current(report)
    check_report(report, REVISION)
    sys.stdout.write(report)


if __name__ == "__main__":
    capture()
