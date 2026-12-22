# Compact computed edges on Linux

[ADR 091](../docs/decisions/091-compact-edges.md) compares `3c506da` with
the compact engine in revision 0.56-compact-edges.1. Git trees for
`crates/engine/src` were `d099875259ef9e71da737ee587c5f2f9e080d725`
and `ae41c63b9ae7d8229022febdd2f850aa50929ccc`. The example, fixtures,
pinned fonts, inflate, Cargo manifests and lock were unchanged.

## Reproduction

Use a checkout of that revision on x86-64 Linux with procfs, Python 3,
cached dependencies and both Git revisions available. From the root:

```sh
set -eu
export RUSTUP_TOOLCHAIN=1.88.0 CARGO_INCREMENTAL=0
shasum -a 256 -c tests/fixtures/SHA256SUMS
mkdir -p target
scratch=$(mktemp -d "$PWD/target/edges.XXXXXXXX")
for build in base compact; do
    rev=3c506da
    if [ "$build" = compact ]; then rev=HEAD; fi
    dir=$scratch/$build
    mkdir "$dir"
    git archive "$rev" Cargo.toml Cargo.lock crates tests/fixtures | tar -xf - -C "$dir"
    (cd "$dir" && cargo build --offline --locked --release --target-dir target -p engine --lib)
    rustc -D warnings --edition 2024 -O -L dependency="$dir/target/release/deps" \
        --extern engine="$dir/target/release/libengine.rlib" benchmarks/compact-edges.rs -o "$dir/probe"
done
cp benchmarks/compact-edges.py "$scratch/"
cd "$scratch"
python3 compact-edges.py > results.txt
python3 - <<'PY' > dense.txt
from runpy import run_path
probe = run_path("compact-edges.py")
probe["load"]()
compare, measure = probe["compare"], probe["measure"]
compare("visible-dense")
measure("visible-dense")
probe["load"]()
print("# complete")
PY
```

The [driver](compact-edges.py) first compares byte streams from separate
[probe](compact-edges.rs) children. Each stream contains HTML, complete
debug-formatted scenes (including ordered items, text, links and anchors)
and all 1024 × 1800 and 320 × 1800 RGBA bytes at scale one. Require 12
matches, including all six [offline cases](README.md#workload). Use the
same pinned Rust compiler on both builds for float formatting.

Six additional trees each contain 100,000 nodes. Visible trees have
49,997 block/text pairs. Hidden trees have 99,994 empty blocks below
a hidden body. In both, literal rows use px and percentages. A second
rule overrides all eight edges with mixed sums on zero rows, every
hundredth starting at zero (500 or 1,000 rows), or every row. Compare
within a case because tag lengths and selector matches vary by density.

Each fresh measured child reports process RSS after style computation
(`smaps_rollup`) and the process high-water mark through both layouts
(`VmHWM`, including parsing, fonts and two scenes, before paint). Report
in KiB. No request, cache flush or app launch. The warm-ups prime OS caches.
Exclude three warm-up pairs, then use all 20 alternating pairs per case.
Stop on a mismatch, child failure, 30-second timeout or incomplete report.
Require the final `# complete`. Keep the dense repeat separate.

## Results on 2026-12-22

[Full run](results/linux-compact-edges.txt) and [dense repeat](results/linux-compact-dense.txt)
on a shared four-vCPU Xeon Platinum 8559C VM, Ubuntu 24.04.5, kernel
6.8.0-147-generic, Rust 1.88.0, Python 3.12.3. Power controls unavailable.
The same HashMap policy yielded 50,001 entries at 57,344 capacity for
visible trees and 99,998 at 114,688 for hidden trees. Occupied style
payload fell by 4,000,080 and 7,999,840 bytes respectively. No coefficient
allocations outside the style. RSS includes spare buckets, allocator
retention and other mappings. It does not count live heap allocations.

Each cell is a median with unscaled median absolute deviation in parentheses,
in KiB. Subtract base from compact within each pair before summarizing,
to limit launch drift and sensitivity to individual outliers.

| Tree | Density | Base peak | Compact peak | Paired peak change | Paired post-style change |
| --- | --- | ---: | ---: | ---: | ---: |
| Visible | Literal | 91,328 (32) | 86,182 (62) | −5,118 (66) | −5,114 (76) |
| Visible | Sparse | 91,306 (62) | 86,248 (32) | −5,116 (68) | −5,052 (64) |
| Visible | Dense | 91,750 (6) | 86,576 (34) | −5,116 (54) | −5,114 (62) |
| Visible | Dense repeat | 91,692 (56) | 86,636 (60) | −5,052 (58) | −5,108 (58) |
| Hidden | Literal | 63,696 (60) | 53,520 (60) | −10,206 (34) | −10,204 (36) |
| Hidden | Sparse | 63,702 (60) | 53,468 (64) | −10,232 (64) | −10,232 (64) |
| Hidden | Dense | 64,476 (28) | 54,300 (4) | −10,204 (36) | −10,232 (60) |

All 140 measured pairs reduced both readings. Timings in raw nanoseconds
were noisy. The visible dense initial layout changed by +3.96 ms (8.88)
and +2.42 ms (11.34) on repeat. Resize changed by −1.69 ms (6.41) and
−2.10 ms (10.36). Summing cascade and both layouts **within each child**
gave paired changes of +5.00 ms (22.47) and +4.00 ms (31.84). A small
slowdown remains possible. Keep the change for the repeatable memory
reduction with constant storage even on dense pages. No speed threshold,
unchanged-build calibration, steady-state claim or Mac result. These
documents exceed the worker HTML limit. Repeat signed worker pressure
and cancellation within existing budgets before any gate review.
