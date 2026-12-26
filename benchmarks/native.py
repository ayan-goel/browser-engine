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
# ADR 248 drops the line breaks after the doctype and <html>, which took two
# text nodes and two visits from each page. ADR 252 paints a marker for each
# of the three list items on index and guide. ADR 254 joins the margins of
# body and its first child there, which takes 16 px from both heights. ADR 257
# takes normal lines from the font and stands pictures on their baseline.
WORK = {
    "index": (2201, 0, 108, 42, 37, "924.2399999999998", "1320.24", 102),
    "guide": (1040, 0, 55, 22, 17, "491.56", "671.56", 53),
    "color": (1734, 2293, 90, 36, 42, "1214.6314734375", "1590.9162734374997", 84),
}
for n in (1000, 10000, 100000):
    WORK[str(n)] = (6*n + 39, 0, n, n//2 + 1, n-6, 10*(n-6), 10*(n-6), n-2)


# Recordings made before ADR 257 use lines of 1.2 times the font size, those
# before ADR 254 hold margins that now meet, those before ADR 252 lack the
# markers, and those before ADR 248 also kept the two nodes.
# They stay readable, but one report is checked against one whole baseline
# and a new capture may only use the current one.
MARKERS = {"index": 3, "guide": 3}
FACTOR = dict(WORK)
for name, *heights in (("index", "967.0400000000002", "1389.440000000001"),
                       ("guide", "509.75999999999993", "701.76"),
                       ("color", "1193.7012", "1569.9859999999996")):
    FACTOR[name] = (*WORK[name][:5], *heights, WORK[name][7])
SEPARATE = dict(FACTOR)
SEPARATE["index"] = (*WORK["index"][:5], "983.0400000000002", "1405.440000000001", 102)
SEPARATE["guide"] = (*WORK["guide"][:5], "525.76", "717.76", 53)
UNMARKED = dict(SEPARATE)
for name, count in MARKERS.items():
    row = SEPARATE[name]
    UNMARKED[name] = (*row[:4], row[4] - count, *row[5:])
EARLIER = dict(UNMARKED)
for name in ("index", "guide", "color"):
    row = UNMARKED[name]
    EARLIER[name] = (*row[:2], row[2] + 2, *row[3:7], row[7] + 2)


def scroll_offset(height):
    return min(257, int(float(height)) - 480)


def baseline(report):
    """Tell the baselines apart by a few values. The caller checks them all."""
    def fact(case, key):
        start = report.find(f"# case={case} ")
        found = re.search(rf"\b{key}=([\d.]+)", report[start:]) if start >= 0 else None
        return found and found[1]

    seen = fact("index", "nodes"), fact("index", "(?:wide_)?items")
    place = fact("guide", "(?:height|offset)")
    for work in (FACTOR, SEPARATE, UNMARKED, EARLIER):
        _, _, nodes, _, items, *_ = work["index"]
        height = work["guide"][5]
        if seen == (str(nodes), str(items)) and place in (height, str(scroll_offset(height))):
            return work
    return WORK


def current(report):
    require(baseline(report) is WORK, "earlier baseline in a new capture")


def require(condition, where):
    if not condition:
        raise ValueError(f"Invalid native report at {where}")


def check_case(lines, case, unit, work=WORK):
    size, assets, nodes, elements, items, height, narrow, visited = work[case]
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
    require(" profile=release toolchain=rustc 1.88.0 " in line, "compiler")
    digest = sha256(MANIFEST.read_bytes()).hexdigest()
    require(next(lines, "") == "# manifest_sha256=" + digest, "fixtures")
    require(next(lines, "") == "# viewport=1024x480 scale=1 resize_width=320 "
            "cache=fresh_document network_requests=0", "viewport")
    require(next(lines, "").startswith("# start_load_1m="), "start")
    work = baseline(text)
    cases = {case: check_case(lines, case, unit, work) for case in work}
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
