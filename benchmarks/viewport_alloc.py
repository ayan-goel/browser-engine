"""Capture or replay Rust requests for the six retained viewport cases on Linux and replay Apple Silicon reports."""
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
from viewport import output, source, use_project_rust

STAGES = ("scroll", "layout", "paint", "resize")
COLUMNS = "# case,phase,iteration,scroll_calls,scroll_bytes,layout_calls,layout_bytes,paint_calls,paint_bytes"
NARROW_ITEMS = {"index": 55, "guide": 24, "color": 58}


def case_rows(lines, case):
    # Pin both display list lengths to ADR 117. Generated rows fit at either width.
    size, assets, nodes, _, items, height, _, visits = WORK[case]
    offset = min(257, int(float(height)) - 480)
    require(next(lines, "") == f"# case={case} nodes={nodes} html={size} assets={assets} "
            f"offset={offset} derived_visits={visits} wide_items={items} "
            f"narrow_items={NARROW_ITEMS.get(case, items)}", case)
    rows = []
    for phase, count in (("warm", 3), ("sample", 100)):
        for i in range(1, count + 1):
            fields = next(lines, "").split(",")
            require(fields[:3] == [case, phase, str(i)] and len(fields) == 9, phase)
            require(all(re.fullmatch(r"[1-9][0-9]*", field) for field in fields[3:]), "counts")
            scroll, wide, layout, scene, paint, narrow = map(int, fields[3:])
            # Both renders currently allocate a fresh RGBA buffer. A change
            # in that contract requires review before reusing this baseline.
            require(wide >= 1024 * 480 * 4 and narrow >= 320 * 480 * 4, "frame")
            if phase == "sample" or i == 1:
                rows.append((scroll, wide, layout, scene, paint, narrow, layout + paint, scene + narrow))
    return rows


def parse(report):
    lines = iter(report.splitlines())
    require(re.fullmatch(r"# revision=[a-f0-9]{40} tree=clean utc=\S+", next(lines, "")), "source")
    require(next(lines, "").startswith(("# Linux ", "# Darwin arm64 ")), "host")
    require(reviewed_compiler(next(lines, ""), "# profile=release jobs=1 "), "compiler")
    require(next(lines, "") == "# manifest_sha256=" + sha256(MANIFEST.read_bytes()).hexdigest(), "manifest")
    require(next(lines, "") == COLUMNS, "columns")
    results = {case: case_rows(lines, case) for case in WORK}
    require(list(lines) == ["# complete"], "completion")
    return results


def capture():
    require(platform.system() == "Linux", "host")
    use_project_rust()
    os.environ.update(LC_ALL="C", CARGO_INCREMENTAL="0")
    revision = source()
    output("sha256sum", "--check", "--quiet", str(MANIFEST))
    target = Path(os.environ.get("CARGO_TARGET_DIR", "target"))
    output("cargo", "build", "--locked", "--offline", "--release", "-j1", "--target-dir",
           target, "-p", "engine", "--example", "viewport-alloc")
    stamp = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    lines = [
        f"# revision={revision} tree=clean utc={stamp}",
        f"# Linux {platform.release()} {platform.machine()} {platform.libc_ver()[0]} {platform.libc_ver()[1]}",
        f"# profile=release jobs=1 {output('rustc', '-V')} {output('cargo', '-V')}",
        "# manifest_sha256=" + sha256(MANIFEST.read_bytes()).hexdigest(),
        COLUMNS,
    ]
    for name in WORK:
        run = subprocess.run([target / "release/examples/viewport-alloc", name], text=True,
                             stdout=subprocess.PIPE, check=True, timeout=240)
        lines.extend(run.stdout.splitlines())
    lines.append("# complete")
    require(source() == revision, "source changed")
    report = "\n".join(lines)
    parse(report)
    print(report)


def replay(report):
    print("case stage unit first steady_min steady_median steady_max")
    for case, rows in parse(report).items():
        # Describe the full range in case cache reuse varies. The midpoint
        # median excludes all three warm-ups, including the reported first.
        for i, (first, *steady) in enumerate(zip(*rows)):
            unit = "calls" if i % 2 == 0 else "bytes"
            print(case, STAGES[i // 2], unit, first, min(steady), median(steady), max(steady))


if __name__ == "__main__":
    if sys.argv[1:] == ["--capture"]:
        capture()
    elif len(sys.argv) == 2:
        replay(Path(sys.argv[1]).read_text())
    else:
        sys.exit("usage: viewport_alloc.py --capture | REPORT")
