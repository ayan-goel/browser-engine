"""Capture or replay the six native viewport workloads. Run from the checkout root."""
from datetime import datetime, timezone
from hashlib import sha256
import os
from pathlib import Path
import platform
import re
from statistics import median
import subprocess
import sys

from native import MANIFEST, WORK, require, reviewed_compiler

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tests/rust"))
from project_rust import use_project_rust

STAGES = ("scroll", "layout", "paint", "resize")
COLUMNS = "# case,phase,iteration,scroll_ns,layout_ns,paint_ns,resize_ns"


def statistics(values):
    # Each case has 100 measured samples. Use nearest rank for p95,
    # retain all outliers and report the unscaled median absolute deviation.
    require(len(values) == 100, "sample count")
    center = median(values)
    spread = median(abs(item - center) for item in values)
    return center, spread, sorted(values)[94]


def case_rows(lines, case, unit="kib"):
    header = next(lines, "")
    size, assets, nodes, _, items, height, _, visits = WORK[case]
    offset = min(257, int(float(height)) - 480)
    prefix = f"# case={case} nodes={nodes} html={size} assets={assets} offset={offset} "
    prefix += f"derived_visits={visits} wide_items={items} narrow_items="
    require(header.startswith(prefix) and header[len(prefix):].isdigit(), case)
    require(int(header[len(prefix):]) > 0, "empty reflow")
    rows = []
    for phase, count in (("warm", 3), ("sample", 100)):
        for i in range(1, count + 1):
            fields = next(lines, "").split(",")
            require(fields[:3] == [case, phase, str(i)] and len(fields) == 7, phase)
            values = list(map(int, fields[3:]))
            require(min(values) > 0 and sum(values[1:3]) == values[3], "resize partition")
            if phase == "sample":
                rows.append(values)
    memory = re.fullmatch(rf"# case={case} peak_rss_{unit}=([1-9][0-9]*) user_s=\d+\.\d+ system_s=\d+\.\d+",
                          next(lines, ""))
    require(memory, "memory")
    # Darwin time reports bytes. Keep sub-KiB precision until formatting.
    kib = int(memory[1]) / 1024 if unit == "bytes" else int(memory[1])
    return [statistics(column) for column in zip(*rows)], kib


def parse(report):
    lines = iter(report.splitlines())
    require(re.fullmatch(r"# revision=[a-f0-9]{40} tree=clean utc=\S+", next(lines, "")), "source")
    host = next(lines, "")
    require(host.startswith(("# Linux ", "# Darwin arm64 ")), "host")
    unit = "bytes" if host.startswith("# Darwin ") else "kib"
    require(reviewed_compiler(next(lines, ""), " profile=release "), "compiler")
    require(next(lines, "") == "# manifest_sha256=" + sha256(MANIFEST.read_bytes()).hexdigest(), "manifest")
    require(next(lines, "").startswith("# start_load_1m="), "start")
    require(next(lines, "") == COLUMNS, "columns")
    results = {case: case_rows(lines, case, unit) for case in WORK}
    require(next(lines, "").startswith("# end_load_1m="), "end")
    require(list(lines) == ["# complete"], "completion")
    return results


def output(*args):
    return subprocess.check_output(args, text=True).strip()


def source():
    require(not output("git", "status", "--porcelain"), "dirty checkout")
    return output("git", "rev-parse", "HEAD")


def capture():
    use_project_rust()
    os.environ.update(LC_ALL="C", CARGO_INCREMENTAL="0")
    require(platform.system() == "Linux", "GNU time required")
    revision = source()
    output("sha256sum", "--check", "--quiet", str(MANIFEST))
    output("cargo", "build", "--offline", "--locked", "--release", "-j1", "--target-dir",
           "target", "-p", "engine", "--example", "viewport")
    cpu = next(line.split(":", 1)[1].strip() for line in Path("/proc/cpuinfo").read_text().splitlines()
               if line.startswith("model name"))
    power = Path("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor")
    governor = power.read_text().strip() if power.exists() else "unknown"
    stamp = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    lines = [
        f"# revision={revision} tree=clean utc={stamp}",
        f"# Linux {platform.release()} {platform.machine()} cpu={cpu} allowed={len(os.sched_getaffinity(0))}",
        f"# governor={governor} profile=release {output('rustc', '-V')} {output('cargo', '-V')}",
        "# manifest_sha256=" + sha256(MANIFEST.read_bytes()).hexdigest(),
        f"# start_load_1m={os.getloadavg()[0]:.2f}",
        COLUMNS,
    ]
    for name in WORK:
        fmt = f"# case={name} peak_rss_kib=%M user_s=%U system_s=%S"
        run = subprocess.run(["/usr/bin/time", "-f", fmt, "target/release/examples/viewport", name],
                             check=True, capture_output=True, text=True, timeout=240)
        lines.extend(run.stdout.splitlines())
        lines.append(run.stderr.strip())
    lines.extend([f"# end_load_1m={os.getloadavg()[0]:.2f}", "# complete"])
    require(source() == revision, "source changed")
    report = "\n".join(lines)
    parse(report)
    print(report)


def replay(report):
    print("case stage median_ms MAD_ms p95_ms process_peak_MiB")
    for name, (columns, kib) in parse(report).items():
        for stage, (center, spread, tail) in zip(STAGES, columns):
            print(f"{name} {stage} {center/1e6:.4f} {spread/1e6:.4f} {tail/1e6:.4f} {kib/1024:.2f}")


if __name__ == "__main__":
    if sys.argv[1:] == ["--capture"]:
        capture()
    elif len(sys.argv) == 2:
        replay(Path(sys.argv[1]).read_text())
    else:
        sys.exit("usage: viewport.py --capture | REPORT")
