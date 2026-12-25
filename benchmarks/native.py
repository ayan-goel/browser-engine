"""Replay default native benchmark reports independently of the timed engine."""
from hashlib import sha256
from pathlib import Path
import re
from statistics import median
import sys

MANIFEST = Path("tests/fixtures/SHA256SUMS")
STAGES = ("html", "css", "images", "fonts", "layout", "paint", "frame", "resize")
# Pin work independently of timing. Changes in geometry or fixture size
# require an explicit review before two reports can share this baseline.
WORK = {
    "index": (2201, 0, 110, 42, 34, "983.0400000000002", "1405.440000000001", 104),
    "guide": (1040, 0, 57, 22, 14, "525.76", "717.76", 55),
    "color": (1734, 2293, 92, 36, 42, "1193.7012", "1569.9859999999996", 86),
}
for n in (1000, 10000, 100000):
    WORK[str(n)] = (6*n + 39, 0, n, n//2 + 1, n-6, 10*(n-6), 10*(n-6), n-2)


def require(condition, where):
    if not condition:
        raise ValueError(f"Invalid native report at {where}")


def reviewed_compiler(line, prefix):
    # Reports taken before ADR 251 stay valid evidence of the older release.
    # The next pin adds itself here once its timings have been reviewed.
    return any(f"{prefix}rustc {release} " in line for release in ("1.88.0", "1.100.1"))


def check_case(lines, case, unit):
    size, assets, nodes, elements, items, height, narrow, visited = WORK[case]
    require(next(lines, "") == f"# case={case} html_bytes={size} resource_bytes={assets} "
            f"nodes={nodes} elements={elements} warmups=3 samples=20", case)
    header = "# case,phase,iteration," + ",".join(s + "_ns" for s in STAGES)
    require(next(lines, "") == header, case)
    rows = []
    for phase, count in [("warmup", 3), ("sample", 20)]:
        for number in range(1, count + 1):
            fields = next(lines, "").split(",")
            require(fields[:3] == [case, phase, str(number)] and len(fields) == 11, case)
            times = [int(v) for v in fields[3:]]
            require(min(times) >= 0 and sum(times[:6]) == times[6] > 0 and times[7] > 0, case)
            if phase == "sample":
                rows.append(times)
                if number == 1:
                    require(next(lines, "") == f"# items={items} height={height} "
                            f"narrow_height={narrow} derived_resize_nodes={visited}", case)

    require(next(lines, "") == "# case,stage,samples,median_ns,mad_ns", case)
    summaries = {}
    # Recompute the even median and unscaled MAD from measured rows only.
    # Neither scheduling delays nor unusually fast samples are discarded.
    for stage, values in zip(STAGES, zip(*rows)):
        center = median(values)
        spread = median([abs(value - center) for value in values])
        fields = next(lines, "").split(",")
        require(fields[:3] == [case, stage, "20"] and
                list(map(float, fields[3:])) == [center, spread], f"{case}/{stage}")
        summaries[stage] = (center, spread)
    match = re.fullmatch(rf"# case={case} peak_rss_{unit}=([1-9][0-9]*) "
                         r"user_s=\d+\.\d+ system_s=\d+\.\d+", next(lines, ""))
    require(match, case)
    rss = int(match[1]) * (1024 if unit == "kib" else 1)
    return (*summaries["frame"], summaries["resize"][0], rss)


def check_report(text, revision):
    lines = iter(text.splitlines())
    require(re.fullmatch("[a-f0-9]{40}", revision), "revision")
    require(next(lines, "").startswith(f"# revision={revision} tree=clean utc="), "source")
    system = next(lines, "")
    require(system.startswith(("# os=Linux ", "# os=Darwin ")), "platform")
    unit = "kib" if system.startswith("# os=Linux ") else "bytes"
    for field in ("cpu", "memory_kib", "affinity", "cpu0_governor"):
        line = next(lines, "")
        require(line.startswith("# " + field + "="), field)
    require(reviewed_compiler(line, " profile=release toolchain="), "compiler")
    digest = sha256(MANIFEST.read_bytes()).hexdigest()
    require(next(lines, "") == "# manifest_sha256=" + digest, "fixtures")
    require(next(lines, "") == "# viewport=1024x480 scale=1 resize_width=320 "
            "cache=fresh_document network_requests=0", "viewport")
    require(next(lines, "").startswith("# start_load_1m="), "start")
    cases = {case: check_case(lines, case, unit) for case in WORK}
    require(next(lines, "").startswith("# end_load_1m="), "finish")
    require(list(lines) == ["# complete"], "trailer")
    return cases


if __name__ == "__main__":
    if len(sys.argv) < 3:
        sys.exit("usage: native.py FULL_REVISION REPORT ...")
    for name in sys.argv[2:]:
        results = check_report(Path(name).read_text(), sys.argv[1])
        print(Path(name).name, "frame_ms mad_ms resize_ms peak_MiB")
        for case, (frame, mad, resize, rss) in results.items():
            print(f"{case} {frame/1e6:.3f} {mad/1e6:.3f} {resize/1e6:.3f} {rss/2**20:.2f}")
