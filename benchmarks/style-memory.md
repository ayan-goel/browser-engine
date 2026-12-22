# Calculated style memory

[ADR 085](../docs/decisions/085-calculated-edges.md) widened the length
stored in every style. The [assessment](../docs/decisions/089-style-memory.md)
compares native release examples at `dc63148` and `5783bc7`. No case uses
`calc()`. This isolates the cost of carrying support on unchanged content,
including any other effects of the changed engine code in these builds.

## Reproduction

Use an Apple Silicon Mac with Python 3, cached Cargo dependencies and the
numbered Rust toolchain. Keep power settings fixed and run serially. From
the repository root, with both commits present, export into fresh scratch.
The source digests cover Cargo manifests and lock, all crates and fixtures.
The [build](style-build.sh) checks them and the 16 fixture hashes before
compiling. Reusing a directory with build artifacts fails the digest check.

```sh
set -eu
export RUSTUP_TOOLCHAIN=1.88.0-aarch64-apple-darwin CARGO_INCREMENTAL=0 LC_ALL=C
git diff --exit-code dc63148 5783bc7 -- Cargo.toml Cargo.lock crates/inflate \
  crates/engine/Cargo.toml crates/engine/examples crates/engine/src/font/fixture tests/fixtures
scratch=$(mktemp -d)
cp benchmarks/style-*.sh benchmarks/style-check.rs benchmarks/style-memory.py "$scratch/"
for rev in dc63148 5783bc7; do
  mkdir "$scratch/$rev"
  git archive "$rev" Cargo.toml Cargo.lock crates tests/fixtures | tar -xf - -C "$scratch/$rev"
done
cd "$scratch"
nice -n 15 sh style-build.sh
sh style-run.sh > first.txt
sh style-run.sh > repeat.txt
for rev in dc63148 5783bc7; do
  (cd "$rev" && cargo test --target-dir target --offline --locked -p engine \
    --release --example offline -j 1 -- --test-threads=1)
done
```

Retain both reports. The [wrapper](style-run.sh) records the environment
and calls the [driver](style-memory.py). The [separate probe](style-check.rs)
uses the unchanged offline pipeline. For each case, compare HTML and all
1,966,080 RGBA bytes across revisions before collecting peaks. Check both
heights, display item count, derived reflow visits, input bytes and node
and element counts against the probe on every launch. Each unmodified
example invocation uses `CASE 0 2`. Its second render must match its own
first frame exactly. Only layout runs at the narrow width.

Each data row represents one fresh child, with Darwin `/usr/bin/time -l`
maximum resident set size in **bytes** and both iterations' raw nanoseconds.
The peak includes both renders, frame retention, checks and teardown.
It excludes the runner, compiler and probe. Use three excluded warm-up pairs
per case to warm OS caches, then 20 adjacent pairs with reversed order
on even pairs. Thus each run has 184 peaks and 368 frame partitions.
Require successful exits, positive peaks, each frame equal to the sum of
its six stages, all four cases, `# complete` and the ending power reading.
Reject partial runs. The driver has no per-child watchdog for the measured
example. Keep the raw timings for audit only. These fresh
processes do not measure steady-state latency or cold system startup.

## Observations on 2026-12-22

[First](results/mac-style-memory.txt) and [repeat](results/mac-style-memory-repeat.txt)
used the same Apple M3 Pro, 18 GiB, macOS 27.2.1, AC power, low power mode
off, Rust 1.88.0 and 1024 × 480 scale-one frames, reflowed at 320.
The Mac was shared. One-minute load ranged from 4.17 to 5.52 at the
endpoints on 12 logical CPUs. Both builds used the same eight pinned faces
and fresh document, image and mask state per iteration. Zero network requests
by construction. No cache flush.

All values below are KiB. Each cell shows the median and unscaled median
absolute deviation in parentheses for 20 observations. Subtract the old
peak from the new peak **within each pair** before taking the median.
This limits sensitivity to individual outliers while preserving paired
variation. Keep both runs separate.

| Nodes | Run | dc63148 | 5783bc7 | Paired change | Paired range |
| --- | --- | ---: | ---: | ---: | ---: |
| 92 (color) | First | 7,872 (16) | 7,904 (112) | +24 (104) | −112 to +192 |
| 92 (color) | Repeat | 7,872 (16) | 7,896 (8) | +32 (32) | −112 to +176 |
| 1,000 | First | 7,864 (8) | 8,008 (8) | +144 (16) | +112 to +176 |
| 1,000 | Repeat | 7,872 (8) | 8,016 (0) | +144 (16) | +112 to +176 |
| 10,000 | First | 16,944 (16) | 16,712 (8) | −240 (16) | −272 to −176 |
| 10,000 | Repeat | 16,944 (8) | 16,704 (0) | −240 (16) | −256 to −208 |
| 100,000 | First | 113,776 (16) | 118,976 (16) | +5,200 (32) | +416 to +5,248 |
| 100,000 | Repeat | 113,776 (16) | 118,960 (16) | +5,192 (24) | +5,152 to +5,232 |

Color spans both signs. The first large-tree run included a high baseline
peak and one pair only 416 KiB apart. The repeat retained the larger median
without that outlier. At 10,000 nodes the lower RSS despite larger structs
shows why payload size alone cannot predict peaks. Allocation reuse,
spare capacity and page residency were not individually measured. No
unchanged-build noise calibration, regression threshold, p95 or speed claim.
