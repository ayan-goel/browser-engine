# Retained paint work on Linux

[ADR 138](../docs/decisions/138-paint-work.md) isolates item clipping.
Compare clean release archives of `debf688f22dd448d267fce28adaa2b102fa7686e`
and revision 0.76-paint-work.1. The Git trees for `crates/engine/src` are
`964105a017c95a6ec3d1ef41c1e8419d56bc4c14` and
`baec8d86dcc22a2f7ecc27da63f44c50021fbcdd`. Both used the same
[probe](paint-work.rs), fixture loader, manifest, fonts, inflate and lock.
The candidate archive came from the staged source tree.

## Reproduction

Use the revision above as HEAD with cached dependencies. Build in new
directories. Profile separately with GNU gprof. Leave the timing binaries
free of profiling flags. Run the [paired driver](paint-work.py) twice.

```sh
set -eu
export RUSTUP_TOOLCHAIN=1.88.0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1
sha256sum -c tests/fixtures/SHA256SUMS
mkdir -p target
scratch=$(mktemp -d "$PWD/target/paint.XXXXXXXX")
for side in base candidate; do
    rev=debf688
    if [ "$side" = candidate ]; then rev=HEAD; fi
    dir=$scratch/$side
    mkdir "$dir"
    git archive "$rev" Cargo.toml Cargo.lock crates tests/fixtures | tar -xf - -C "$dir"
    (cd "$dir" && cargo build --offline --locked --release -p engine --lib)
    rustc --edition 2024 -D warnings -O -L dependency="$dir/target/release/deps" \
        --extern engine="$dir/target/release/libengine.rlib" benchmarks/paint-work.rs -o "$dir/probe"
done
dir=$scratch/base
rustc --edition 2024 -D warnings -O -L dependency="$dir/target/release/deps" \
    --extern engine="$dir/target/release/libengine.rlib" benchmarks/paint-work.rs \
    -C link-arg=-pg -C relocation-model=static -o "$dir/profile"
(cd "$dir" && yes paint | head -n 1500 | ./profile 100000 > cycles.txt &&
    gprof -bp ./profile gmon.out)
for run in a b; do
    python3 -B benchmarks/paint-work.py "$scratch/base/probe" "$scratch/candidate/probe" \
        > "$scratch/$run.txt"
done
```

## Work counts

On December 22, 2026, the [flat profile](results/paint-profile-debf688.txt)
sampled the executable at 100 Hz, including setup, 1,500 top resets,
scrolls, repaints and checks. Of 534 attributed ticks, 475 fell in
`Painter::draw`, including inlined work. The profiler does not cover
all shared library code or supply Rust call counts. The ordinary release
disassembly (`objdump -Cd`) placed the intersection before paint dispatch
in the base and after vertical tests in the candidate's two box paths.

The probe counts items, text and vertically disjoint nontext boxes
in each actual display list. It requires no explicit clips, uses scale
one and checks identical workload headers. For these scenes, derive the
number of full item-box intersections from all items in the base and
subtract the last two counts in the candidate. This excludes independent
mask and decoration clipping. It measures neither instructions nor pixels.
Each cell lists wide scroll / narrow repaint.

| Case | Visits and base intersections | Text | Distant boxes | Candidate intersections |
| --- | --- | --- | --- | --- |
| index | 34 / 55 | 34 / 55 | 0 / 0 | 0 / 0 |
| guide | 14 / 24 | 14 / 24 | 0 / 0 | 0 / 0 |
| color | 42 / 58 | 21 / 37 | 7 / 12 | 14 / 9 |
| 1,000 | 994 / 994 | 497 / 497 | 472 / 472 | 25 / 25 |
| 10,000 | 9,994 / 9,994 | 4,997 / 4,997 | 4,972 / 4,972 | 25 / 25 |
| 100,000 | 99,994 / 99,994 | 49,997 / 49,997 | 49,972 / 49,972 | 25 / 25 |

## Paired observations

[Run A](results/paint-work-a.txt) and [run B](results/paint-work-b.txt)
used the same shared four-vCPU Xeon Platinum 8559C VM, Ubuntu 24.04.5,
Linux 6.8.0-147-generic x86-64, Rust 1.88.0, Python 3.12.3 and binutils
2.42. One-minute load readings ranged from 6.34 to 6.63. Power controls
were unavailable. No network or input events. Each workload header lists
nodes, HTML bytes, asset bytes, offset and the two count triples above.
The largest generated document exceeds the isolated HTML limit.

For each case compare both complete debug-formatted scenes and the
three RGBA buffers in separate processes. All 76,245,883 bytes across
six cases matched on each run. Then retain two processes. Use the
[ADR 117](../docs/decisions/117-viewport-cost.md) painter lifetime,
widths (1024 and 320), height (480) and scroll (45 for guide, 257
elsewhere). Keep both layouts prepared. No parse or layout in a cycle.
Reset to the wide top before each pair member. Time only scroll and
narrow render with the scroll result live. Check all three frames
against separate reference paints after or outside timing. Record each
child's Linux VmHWM in KiB before exit, including setup and references.

Drop indices −3 through −1 from statistics. Alternate the starting slot
to balance drift over 20 measured pairs per case. Slot 0 is the base.
Subtract within pairs before summarizing. Raw summaries include both
absolute medians and paired median changes with unscaled median absolute
deviations (MAD) in nanoseconds. Keep outliers. Require both completion
markers. Below are the largest case's observations in milliseconds,
median (MAD).

| Run | Stage | Base | Candidate | Paired change |
| --- | --- | --- | --- | --- |
| A | Scroll | 1.364 (0.268) | 1.085 (0.195) | −0.181 (0.135) |
| A | Repaint | 1.793 (0.246) | 1.462 (0.204) | −0.265 (0.261) |
| B | Scroll | 1.675 (0.287) | 1.513 (0.276) | −0.402 (0.421) |
| B | Repaint | 2.524 (0.214) | 2.250 (0.156) | −0.119 (0.244) |

Typical variation exceeded some paired changes. The color scroll change
even changed sign between captures. Only the reduction in full intersections
is established. No speed claim, regression threshold, p95, signed worker
memory estimate, desktop latency or Apple Silicon measurement.
