# Apple Silicon replay

**2026-12-22 · M6 · V03–V04 · Apple M3 Pro, arm64 macOS 27.2.1**

[ADR 117](../docs/decisions/117-viewport-cost.md) defines the scroll and
resize timings. [ADR 119](../docs/decisions/119-viewport-alloc.md)
defines the allocation counters. The cases use in-memory documents,
a CPU painter and fixed font files. No navigation, service, screen
capture, user input or network work enters the measurement.

## Reproduction

Use the repository's pinned Rust 1.88.0 Apple Silicon toolchain and cached
locked dependencies. Use three clean copies of the repository. For the
original six-case first-frame run at `258b29d`, use the [native
collector](README.md#replay-a-default-run). For retained viewport runs,
copy `native.py`, `viewport.py`, `viewport_alloc.py` and `retained_mac.py`
from this revision's benchmarks folder into ignored `target/` under
both `d9835dd` and `ae8c64b`. The [collector](retained_mac.py) maps each
exact Git tree to its full commit. It rejects a changed index, tracked
difference, unexpected source or fixture checksum mismatch. A verified
staged source tree also works without an attached Git history.

From each retained checkout, run one operation at a time, in the order
baseline then candidate for A and candidate then baseline for B. Use a
separate process for each case. Run timing measurements away from builds.
Use `b` in the second pass. Keep the system power mode unchanged.

```sh
export RUSTUP_TOOLCHAIN=1.88.0-aarch64-apple-darwin
run=a
nice -n 15 python3 -B target/retained_mac.py viewport-alloc > "target/allocation-$run.txt"
nice -n 15 python3 -B target/retained_mac.py viewport > "target/viewport-$run.txt"
python3 -B target/viewport_alloc.py "target/allocation-$run.txt"
python3 -B target/viewport.py "target/viewport-$run.txt"
```

## Allocation results

| Revision | First run | Repeat |
| --- | --- | --- |
| Before · `d9835dd` | [A](results/mac-viewport-alloc-d9835dd-a.txt) | [B](results/mac-viewport-alloc-d9835dd-b.txt) |
| Combined · `ae8c64b` | [A](results/mac-viewport-alloc-ae8c64b-a.txt) | [B](results/mac-viewport-alloc-ae8c64b-b.txt) |

All 1,236 paired cycles matched the [Linux layout table](README.md#block-layout-storage).
The large tree went from 150,027 to 50,035 layout requests and from
97,742,797 to 62,544,845 requested bytes. Each case decreased on both
measures. Neither scroll nor repaint counters changed between builds.
The [replay test](test_apple.py) checks both orders and every raw row.
Use `python3 -B benchmarks/test_apple.py` from this checkout's root.

Between platforms the only difference was the first Index scroll warm-up.
The Mac requested 2,391,596 bytes over 450 calls versus 2,391,604 on
Linux. This occurred on both builds and repeats. All steady-state entries
agreed. The Mac ran other verification work during allocation collection,
which used only the calling thread's allocator counters. No clock or RSS
claim follows from these counters. The combined build also includes
[white-space aliases](../docs/decisions/123-space-flow.md). The
[isolated Linux comparison](../docs/decisions/120-layout-storage.md)
covers the storage change separately.

## Native frame observations

At `258b29d`, three warm-ups preceded 20 fresh documents per process.
The first frame starts with the bytes available and ends with RGBA.
Reflow measures layout alone. Entries give [run A](results/mac-native-258b29d-a.txt)
and [run B](results/mac-native-258b29d-b.txt) in that order.

| Case | First frame median ms | Frame MAD ms | Reflow median ms | Peak MiB |
| --- | --- | --- | --- | --- |
| index | 1.325 / 1.298 | 0.286 / 0.206 | 0.107 / 0.115 | 8.328 / 10.094 |
| guide | 0.636 / 0.684 | 0.036 / 0.038 | 0.034 / 0.036 | 8.203 / 8.078 |
| color | 0.802 / 0.798 | 0.003 / 0.007 | 0.039 / 0.038 | 8.375 / 8.375 |
| 1000 | 0.354 / 0.350 | 0.005 / 0.005 | 0.085 / 0.084 | 8.328 / 8.312 |
| 10000 | 2.303 / 2.338 | 0.006 / 0.006 | 0.847 / 0.860 | 17.172 / 17.125 |
| 100000 | 30.551 / 30.566 | 0.371 / 0.442 | 13.778 / 14.121 | 692.594 / 692.703 |

## Retained viewport observations

Each process reused its scene and painter for three warm-ups and 100
measured cycles. The scroll interval covers the second frame. Resize
includes narrow layout and paint. Use nearest-rank p95 and unscaled
median absolute deviation. [Before A](results/mac-viewport-d9835dd-a.txt)
and [before B](results/mac-viewport-d9835dd-b.txt) used `d9835dd`.
[Combined A](results/mac-viewport-ae8c64b-a.txt) and
[combined B](results/mac-viewport-ae8c64b-b.txt) used `ae8c64b`.
The table shows A / B. Timings are milliseconds, rounded to three decimals. A displayed zero can reflect rounding.

| Build | Case | Scroll median | Resize median | Resize MAD | Resize p95 | Peak MiB |
| --- | --- | --- | --- | --- | --- | --- |
| d9835dd | index | 0.078 / 0.102 | 0.120 / 0.155 | 0.003 / 0.028 | 0.131 / 0.251 | 11.172 / 11.188 |
| d9835dd | guide | 0.074 / 0.072 | 0.083 / 0.081 | 0.000 / 0.000 | 0.086 / 0.084 | 11.016 / 10.984 |
| d9835dd | color | 0.158 / 0.157 | 0.089 / 0.088 | 0.000 / 0.000 | 0.094 / 0.089 | 11.172 / 11.172 |
| d9835dd | 1000 | 0.048 / 0.047 | 0.105 / 0.104 | 0.001 / 0.001 | 0.110 / 0.108 | 11.203 / 11.234 |
| d9835dd | 10000 | 0.086 / 0.084 | 0.929 / 0.901 | 0.006 / 0.003 | 0.988 / 0.946 | 20.125 / 20.156 |
| d9835dd | 100000 | 0.456 / 0.457 | 13.916 / 13.041 | 0.470 / 0.580 | 15.041 / 14.690 | 763.281 / 763.328 |
| ae8c64b | index | 0.099 / 0.096 | 0.149 / 0.150 | 0.029 / 0.023 | 0.260 / 0.213 | 11.109 / 11.078 |
| ae8c64b | guide | 0.072 / 0.072 | 0.081 / 0.080 | 0.000 / 0.000 | 0.084 / 0.083 | 10.703 / 10.719 |
| ae8c64b | color | 0.165 / 0.157 | 0.086 / 0.086 | 0.000 / 0.001 | 0.091 / 0.088 | 11.000 / 11.016 |
| ae8c64b | 1000 | 0.047 / 0.047 | 0.077 / 0.077 | 0.000 / 0.000 | 0.080 / 0.084 | 11.125 / 11.125 |
| ae8c64b | 10000 | 0.084 / 0.084 | 0.649 / 0.650 | 0.002 / 0.002 | 0.654 / 0.656 | 20.125 / 20.094 |
| ae8c64b | 100000 | 0.456 / 0.456 | 9.857 / 9.959 | 0.224 / 0.228 | 11.691 / 11.461 | 763.281 / 763.250 |

These measurements use two process pairs with reversed order.
The 100 repetitions within one process share caches and scheduling
conditions. They cannot replace the [alternating build pairs](../docs/verification.md#comparing-builds)
needed for a speed claim. Keep these absolute observations separate from
input-to-display latency. RSS includes the reference frames, scene
comparisons, allocator retention and VM mappings. On the largest native
case all four process peaks were above 760 MiB even with fewer requests.
The 600,039-byte synthetic input exceeds the 64 KiB signed worker limit.
These peaks do not measure signed tab memory or establish a leak.
