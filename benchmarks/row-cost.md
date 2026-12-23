# Block edge costs

[ADR 195](../docs/decisions/195-row-cost.md) follows the [integrated
comparison](short-layout.md#integrated-comparison). The baseline is
`df839dba8cd82e06f9c5cca8e740fa05afc17533`, with the same engine
source tree as the earlier Mac candidate. The staged candidate tree
predates the reports and documentation. Check the engine source IDs
to reproduce it from the final commit.

## Profile

From the baseline, follow the [Linux profile](short-layout.md#profile)
with just `'1000 9000' '100000 60'` and retain 30 lines per flat
profile. The [100 Hz samples](results/row-profile.txt) include both widths,
initialization and output comparisons. On the two sizes the traversal
walk accounted for 24.37% and 25.97% respectively, block opening for
5.38% and 7.14% and closing for 2.51% and 1.95%. Inlining and missing
shared-library samples limit attribution. In the baseline disassembly
(`objdump -dC`), opening called the array drain and edge resolver twice
each, closing once each. Only the bottom side contributed to closing.

## Reproduction

Use the [short-layout runner](short-layout.sh) with the same [inputs,
warm-ups and counters](short-layout.md#method). On x86-64 Linux with
Rust 1.88.0, cached dependencies and wasm32-unknown-unknown installed,
run from the candidate checkout. Check the platform and both pairs of
tree IDs in the generated inputs report.

```sh
export RUSTUP_TOOLCHAIN=1.88.0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1
nice -n 12 taskset -c 2 sh benchmarks/short-layout.sh df839db HEAD
```

For Apple Silicon use both local tree IDs without Linux affinity.
Use the same candidate checkout for both probes. Compare with the older
baseline separately using `native` because its guest inputs differ.
Keep the reports and verify identical scene and frame bytes. Do not
subtract results across hosts or captures.

```sh
export RUSTUP_TOOLCHAIN=1.88.0-aarch64-apple-darwin
candidate=$(git rev-parse 'HEAD^{tree}')
nice -n 12 sh benchmarks/short-layout.sh 6b5107edb003ddc9800f2cd2d0c3136ae2b5fc13 "$candidate"
nice -n 12 sh benchmarks/short-layout.sh 9685559b169fd2a8a3ae5a511e235ba7d15f5323 "$candidate" native
```

## Repeated rows

The first pixel path returned eight tagged lengths. Its two exploratory
1,000-node narrow changes were −8.79 and +3.06 µs. Returning pixels
directly gave −7.06 and −0.46 µs. Inlining that path and skipping
conversion on two automatic axes gave −14.72 and −14.62 µs. All six
changes were smaller than their paired MAD. A separate Linux process
CPU diagnostic included output checks and both widths, with mixed
results. Use the fresh builds below to assess the combined change.

To separate the run-to-run variation from the paired measurements,
build the same timing probe once on each exact revision. These commands
assume Bash and the Linux environment above. Keep both probes on CPU 2.

```sh
mkdir -p target/row
for revision in df839db HEAD; do
    dir="$PWD/target/row/$revision"
    mkdir -p "$dir"
    git archive "$revision" Cargo.toml Cargo.lock crates tests/fixtures | tar xf - -C "$dir"
    (cd "$dir" && nice -n 12 cargo build --offline --locked --release -p engine --lib)
    nice -n 12 rustc --edition 2024 -D warnings -O -L dependency="$dir/target/release/deps" \
        --extern engine="$dir/target/release/libengine.rlib" benchmarks/line-speed.rs \
        --cfg timing -o "$dir/timing"
done
nice -n 12 taskset -c 2 python3 -B benchmarks/row-repeat.py target/row/{df839db,HEAD}/timing
```

The [repeat driver](row-repeat.py) compares the two output streams once
per case and reuses the original alternating schedule. Each process pair
uses independent computed maps and fresh allocations. Retain all trials,
including preemptions. Take the median of the per-process paired medians
for each width and the unscaled MAD across those medians. This limits
the influence of a single unfavorable placement or scheduling interval.
It sets no performance threshold or significance claim.

## Linux results

The [recorded trees](results/row-inputs.txt) ran December 23, 2026 on
the shared four-vCPU Xeon Platinum 8559C VM with Ubuntu 24.04.5,
Linux 6.8.0-147-generic x86-64, Rust 1.88.0 and Python 3.12.3. Power
controls were unavailable. The one-minute load ranged from 4.75 to
5.06 across the two full layouts and callback replays.

[Layout A](results/row-layout-a.txt) and [layout B](results/row-layout-b.txt)
each matched 85,527,647 scene and focused frame bytes, including
cancellation and recovery checks. [Replay A](results/row-replay-a.txt)
and [replay B](results/row-replay-b.txt) each matched 27,341,868 bytes.
The paired median changes below use microseconds per full layout after
three warm-ups and 20 alternating pairs. Parentheses give the unscaled
MAD of the changes. The raw reports include absolute times for both
builds, input counts and process peaks.

| Nodes | Width | Base A | Candidate A | Change A | Change B |
| --- | --- | --- | --- | --- | --- |
| 1,000 | 1,024 | 301.12 | 264.73 | −19.84 (33.79) | −12.81 (45.13) |
| 1,000 | 320 | 293.29 | 250.87 | −34.04 (20.92) | −16.01 (43.43) |
| 10,000 | 1,024 | 1,967.50 | 2,006.44 | +89.13 (307.87) | −551.07 (919.31) |
| 10,000 | 320 | 2,040.51 | 2,053.66 | +32.21 (193.91) | −321.96 (127.56) |
| 100,000 | 1,024 | 39,872.86 | 39,824.68 | −2,405.52 (8,032.56) | +5,011.66 (8,852.19) |
| 100,000 | 320 | 30,612.36 | 30,968.69 | +88.67 (3,785.95) | −1,733.02 (1,900.11) |

Only one of four 1,000-node reductions exceeded the paired MAD.
All four 100,000-node changes fell inside it. Ordinary pages varied.
At 320 px index rose 2.77 and 2.88 µs, guide rose 0.17 and 0.07 µs
and color fell 0.29 then rose 19.00 µs. At 1,024 px color rose
17.30 µs in B (6.48 MAD) after falling 0.94 µs in A (11.95 MAD).
The wide Latin and Mixed controls each regressed beyond their paired
MAD in one run. No general page speed claim.

### Fresh process pairs

In the [additional row runs](results/row-repeat.txt), the following
values are medians in microseconds across independent process pairs.
The two width columns show paired change with between-run MAD in
parentheses. Counts show how often the paired median fell at each
width, wide first. Keep these separate from individual-pair dispersion
in the full layout results.

| Nodes | Runs | 1,024 px | 320 px | Runs with reductions |
| --- | --- | --- | --- | --- |
| 1,000 | 20 | −18.15 (16.33) | −16.84 (4.69) | 16 and 19 |
| 10,000 | 6 | −228.03 (158.71) | −246.19 (53.65) | 4 and 6 |
| 100,000 | 6 | −2,267.21 (2,935.18) | −2,310.32 (2,073.47) | 4 and 4 |

The narrow 1,000-node effect repeated most consistently. The large
page had higher variation and fewer runs. Its full-layout and repeated
results leave the size of the Linux effect uncertain.

### Allocations and guest work

The 22 [allocation rows](results/row-alloc.txt) agreed exactly. Full
layout process peak changes ranged from −152 to +236 KiB. Both
[guest captures](results/row-guest.txt) agreed on all counters and
matched 5,309,726 complete native reply bytes each. Linear memory
was unchanged on every request. Fuel fell on 14 of 16 requests,
including 760,966 units at both widths on 1,000 nodes (2.25–2.28%).
**Color used more fuel** at both widths, rising by 391,765 units
(1.19%) at 1,024 and 392,549 (1.21%) at 320. These are whole-request
counts. They do not isolate the cause. The report test records both
increases separately and checks the original budget on every request.
No exhaustion occurred. The [fixed partial-paint checks](../docs/progress.md#block-edge-costs)
failed separately.

## Isolated Apple Silicon comparison

Use the full command above at the isolated ADR 195 revision, `3e29da9`. The
[recorded inputs](results/row-apple-inputs.txt) identify the staged
candidate before writing up the results. The engine source trees are
identical to those in the comparison with `df839db`. M3 Pro, Darwin
27.2.0 arm64, Rust 1.88.0, one build job and local fixtures only.

Both [layout A](results/row-apple-layout-a.txt) and [layout B](results/row-apple-layout-b.txt)
matched 85,527,647 serialized scene and frame bytes. The [allocations](results/row-alloc.txt)
and [16 guest comparisons](results/row-guest.txt) matched Linux exactly.
Linear memory held steady. Fuel fell in 14 pairs, including 2.25–2.28%
for 1,000 nodes. Color cost 1.19% and 1.21% more at 1,024 and 320 px.
The isolated [callback A](results/row-apple-replay-a.txt) and
[callback B](results/row-apple-replay-b.txt) use the same text code
on both sides.

Each cell gives the median paired difference in microseconds followed
by its unscaled MAD. Negative values favor the candidate. Each capture
alternates process order after three warmups and keeps 20 sample pairs.

| Nodes | Wide A | Narrow A | Wide B | Narrow B |
| ---: | ---: | ---: | ---: | ---: |
| 1,000 | −12.81 ± 0.98 | −12.52 ± 0.75 | −13.44 ± 1.25 | −12.81 ± 0.58 |
| 10,000 | −111.83 ± 17.29 | −132.06 ± 12.23 | −127.35 ± 71.90 | −140.50 ± 42.21 |
| 100,000 | −594.15 ± 703.06 | −825.69 ± 278.75 | −964.92 ± 552.37 | −783.31 ± 649.21 |

The 1,000-node gain was 12.95–13.91% of the corresponding baseline median.
All four 100,000-node deltas favored the change, with one smaller than
the MAD. Short Latin rows were 0.40–0.61 µs slower within dispersion.
Index, guide and color paired differences ranged from −1.46 to +0.19 µs.
These are layout-only measurements on a shared host. They do not
establish first-frame latency or performance on live sites.

## Integrated Apple Silicon comparison

Compare `070da2c` directly with `d241d6a` using the native command
above from the latter checkout. This spans the original short-line
work, both sets of CSS changes and the block edge change. The
[inputs](results/row-integrated-inputs.txt) give the exact trees.
Use [layout A](results/row-integrated-layout-a.txt) and
[layout B](results/row-integrated-layout-b.txt) for end-to-end layout
times. [Replay A](results/row-integrated-replay-a.txt) and
[replay B](results/row-integrated-replay-b.txt) isolate text callbacks.
Both layout captures matched the 85,527,647-byte output comparison
and the same 22 allocation rows. This comparison excludes guest work.

Median paired changes in microseconds, with the same widths and
dispersion calculation as the isolated run above, were as follows.

| Nodes | Wide A | Narrow A | Wide B | Narrow B |
| ---: | ---: | ---: | ---: | ---: |
| 1,000 | −4.23 ± 1.77 | −5.40 ± 0.88 | −7.23 ± 1.08 | −7.15 ± 0.75 |
| 10,000 | −56.67 ± 19.56 | −51.83 ± 3.65 | −52.50 ± 24.56 | −48.86 ± 6.13 |
| 100,000 | −1,133.85 ± 709.63 | −612.21 ± 265.44 | −1,029.37 ± 894.13 | −602.63 ± 105.71 |

The prior 1,000-node regression reversed at both widths. Relative
to the older baseline, paired medians fell 4.6–7.9% on 1,000 nodes
and 4.8–7.9% on 100,000 nodes. The ordinary pages were mixed.
Index rose 3.73 and 4.19 µs in A and fell 2.10 and 1.21 µs in B.
Guide fell by 0.04–0.56 µs. Color moved between −0.31 and +0.42 µs.
All four short Latin changes were within paired MAD. These data
support a repeated-block improvement only.
