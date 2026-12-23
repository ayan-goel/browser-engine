# Short line measurement

[ADR 190](../docs/decisions/190-short-layout.md) compares
`070da2c2696759a63039d80340e6c7fc68c4c42c` with the isolated
0.86-short-layout.1 candidate. The engine source trees are
`a73b51fc67611f41257c4b3db948fac17ced9c5b` and
`0c93ba92f4de232c69c26d82ae8e2402a6787b91`.
The earlier [positioning](metrics-speed.md) and [setup](flow-cost.md)
comparisons have different baselines. Do not subtract those timings
from this study.

## Reproduction

Use the isolated candidate checkout at `d1d3b26`, both Git trees already local,
Python 3.10+, Rust 1.88.0, cached locked dependencies and the installed
wasm32-unknown-unknown standard library. Run from the repository root.
The [runner](short-layout.sh) also accepts a staged tree from
`git write-tree` as its second argument. It verifies the fixtures and
common build inputs, makes independent release libraries and modules,
and uses one build job. It prints the directory under target containing
inputs.txt, both raw timing reports per study, allocation and guest
reports. The temporary build directories are removed on exit.

On Linux use the same CPU for both probes. On Apple Silicon use the
same two local revisions with the Darwin toolchain. The final optional
`native` argument omits both guest builds and measurements only.

```sh
RUSTUP_TOOLCHAIN=1.88.0 nice -n 12 taskset -c 2 sh benchmarks/short-layout.sh 070da2c HEAD
RUSTUP_TOOLCHAIN=1.88.0-aarch64-apple-darwin nice -n 12 sh benchmarks/short-layout.sh 070da2c HEAD
```

## Profile

From the unchanged Linux baseline, prior to adding the short case, run
the following under Bash with incremental compilation disabled and one
Cargo job. This profile is separate from both release captures.

```sh
mkdir -p target/short
nice -n 12 cargo build --offline --locked --release -p engine --lib
nice -n 12 rustc --edition 2024 -D warnings -O -L dependency=target/release/deps \
    --extern engine=target/release/libengine.rlib benchmarks/line-speed.rs \
    -C link-arg=-pg -C relocation-model=static -o target/short/profile
(
    cd target/short
    for item in 'index 18000' 'guide 30000' 'color 36000' '1000 3500' 'latin 1000'; do
        set -- $item
        echo "# $item"
        yes layout | head -n "$2" | taskset -c 2 nice -n 12 ./profile "$1" > "$1.cycles"
        head -1 "$1.cycles"
        gprof -bp ./profile gmon.out | head -n 22
    done
)
```

The [100 Hz flat samples](results/short-profile.txt) include initialization,
both widths and reference checks. Summing Prefix::measure, Ascii::measure,
Ascii::extend and Font::measure gave 39.77% on index, 36.30% on guide
and 24.50% on color. On 1,000 nodes only Ascii::measure appeared among
the leading samples at 1.94%. Traversal and box operations dominated
there. Inlining and unobserved shared-library work limit attribution.

## Method

Each Linux capture uses the shared Xeon Platinum 8559C VM (four vCPUs),
Ubuntu 24.04.5, Linux 6.8.0-147-generic x86-64, Rust 1.88.0 and Python
3.12.3 on December 23, 2026. Other builds can preempt these processes.
CPU affinity restricts migration. Power settings were unavailable.

The [probe](line-speed.rs) retains parsed HTML, computed styles, decoded
assets and eight pinned faces. Use [the ten line controls](line-speed.md#work)
and a short Latin link with four repetitions of the same sentence as
Latin. Index, guide, color, the 1,000, 10,000 and 100,000 node rows
and Short use 1,024 then 320 px. Latin, Mixed, Marks and Limit use
2,048 then 320 px. Headers give node count, HTML and resource bytes,
wide width, then runs, calls and UTF-8 bytes offered at each width.

Before timing, require complete scene descriptions and focused 480-row
RGBA to match across builds. Check partial cancellation, recovery,
cold paint and layout equality against ordinary measurement. Time
layout including a new callback through final placement, excluding
paint, output checks and final scene drop. A separate binary records
every call's owned text, font and expected advance in order outside
timing. Check bit equality before [replaying](short-replay.rs) 32
fresh callback sequences per interval to amortize the clock. This
diagnostic includes loop and trace reads and uses different memory
locality from layout. Never subtract it from layout time.

The [driver](short-layout.py) uses the [retained protocol](paint-work.py).
Drop three warm-ups and alternate the first process across 20 pairs to
balance drift. Subtract baseline within each pair. Report the median
and unscaled median absolute deviation (MAD) to limit outlier influence,
retaining pauses in the raw reports. No speed threshold or p95.
Process peaks include setup and comparisons. The separate
[allocation counter](../docs/decisions/119-viewport-alloc.md) measures
requests including full reallocations, excluding stack and live heap.

For the eight replay inputs compare v4 replies at the same two widths
and 96 rows, offset and policy mask zero. Supply the color stylesheet
and three image records. Require two equal native frames and the same
complete bytes from both fresh interpreters. Keep the ordinary
500 million fuel, 192 MiB linear memory and five-second timeout.
Repeat guest and allocation observations exactly. The two larger
row controls and scalar stress case are native layout controls only.

## Exploratory trials

These [initial observations](results/short-trials.txt) used the same
release flags, eight trace inputs and 20 retained pairs after three
warm-ups. The trial harness used the driver's `capture` directly,
with separate timing and replay binaries. Each row gives the two
absolute medians in ns, then the median and MAD of paired changes
relative to the base median. Replay rows are batches of 32. Use the
full captures below for parity, raw data and final results.

- Lazy moved the mutable borrow and key initialization after admission.
  Callback time on the one-letter rows fell 19.7–24.3%, but layout
  rose 0.8–12.8%, all within the paired MAD.
- Byte tried one common loop that updated a full pen after each byte.
  Index callback time rose 18.4–39.4%. The release binary retained an
  out-of-line pen addition. Discard that version.
- Direct restored the independent standalone loop and allowed inlining.
  Each out-of-range byte restarted mixed measurement from zero. The
  three ordinary callback traces fell 8.6–16.0%, but an accent near
  the end of a long word could repeat almost all its metric lookups.
- Continue carried the last ASCII slot, glyph ID and total into the
  mixed suffix on that miss. All 32 callback changes were negative,
  including 5.7–18.7% savings on the three ordinary pages. Full layout
  was noisier. Wide color rose 4.0% in the second run (13.8% MAD).
  Keep this approach for the independent rebuild.

## Linux results

Using the [recorded inputs](results/short-inputs.txt), both [layout A](results/short-layout-a.txt)
and [layout B](results/short-layout-b.txt) matched 85,527,647 bytes of
scenes and frames. The staged tree in the inputs predates the reports
and documentation. Use the engine source IDs above to check identity.
One-minute load ranged from 3.69 to 5.12 across layout and trace captures.

Values are microseconds per complete layout. A shows the two absolute
medians and the paired change. B repeats the paired change. Parentheses
give the corresponding MAD. Both complete reports include all absolute
values. Percentages below divide the paired median by the base median.

| Input | Width | Base A | Candidate A | Change A | Change B |
| --- | --- | --- | --- | --- | --- |
| Index | 1,024 | 107.41 (6.21) | 99.83 (2.92) | −8.41 (8.23) | −3.64 (28.19) |
| Index | 320 | 103.53 (3.50) | 96.14 (4.00) | −6.32 (4.09) | −7.52 (30.63) |
| Guide | 1,024 | 48.04 (2.12) | 44.98 (2.02) | −2.71 (3.19) | −6.54 (11.53) |
| Guide | 320 | 45.67 (1.64) | 44.14 (1.82) | −1.93 (1.17) | −5.27 (13.44) |
| Color | 1,024 | 61.67 (3.18) | 58.20 (2.50) | −0.58 (5.39) | −1.41 (24.30) |
| Color | 320 | 59.36 (1.27) | 58.01 (2.23) | −0.44 (2.98) | −1.73 (5.29) |
| 1,000 nodes | 1,024 | 189.90 (9.25) | 189.89 (11.56) | −0.18 (15.08) | −11.62 (19.73) |
| 1,000 nodes | 320 | 167.09 (4.26) | 166.25 (5.24) | −2.11 (21.95) | +1.29 (19.10) |
| Short | 1,024 | 10.57 (0.68) | 9.54 (0.49) | −0.80 (0.45) | −0.33 (0.32) |
| Short | 320 | 9.02 (0.19) | 8.51 (0.17) | −0.52 (0.18) | −0.32 (0.16) |

Short saved 3.0–7.5%, Latin 8.6–9.3% and Mixed 3.7–8.4%. Each of those
changes exceeded its paired MAD in both captures. All 12 paired changes
on index, guide and color were negative, but nine were smaller than
their MAD. The second capture had enough noise to obscure all six.
Narrow Marks rose 13.64 µs (18.11) then fell 20.34 µs (26.94).
Limit fell 2.2–9.2%. Wide 10,000 nodes changed by +3.1% then −2.2%.
At 100,000 nodes **all four** paired changes went up, by 0.3–12.4%,
each within its MAD. A faster callback alone does not establish faster
layout of repeated rows.

### Isolated measurement

[Replay A](results/short-replay-a.txt) and [replay B](results/short-replay-b.txt)
each matched 27,341,868 bytes on their eight-case subset. All 32 paired
median changes favored the candidate. Index, guide and color saved
7.2–17.6%, with the two guide results in B smaller than the paired
MAD. The 497 one-letter measurements saved 48.1–57.1%. At 320 px in
B these calls took 4.57 then 1.96 µs per sequence, with a paired
change of −2.61 µs (0.08). Divide the raw batch results by 32 for this
comparison. Differences in compiler inlining, data locality and VM
scheduling make this a diagnostic of font work only.

### Allocation and interpretation

All [22 allocation rows](results/short-alloc.txt) agreed on calls
and requested bytes. Across the two full layout reports process peak
changes ranged from −140 to +256 KiB. Each [guest capture](results/short-guest.txt)
matched 5,309,726 reply bytes across 16 requests with no exhaustion.
Linear memory was unchanged throughout. Fuel fell on every request,
by 0.71–5.16%, including 329,385 and 325,832 fewer units for index.
The two captures agreed exactly on every counter. These are complete
operation costs, including setup, layout and paint. No inference about
partial fill positions, elapsed interpreter time or signed workers.
Both unchanged fixed partial-paint controls failed in debug and
release. See the [separate diagnostics](../docs/progress.md#short-line-measurement).

## Apple Silicon replay

Use the [recorded inputs](results/short-apple-inputs.txt) for the
isolated comparison of `070da2c` and `d1d3b26`. The temporary checkout
used their Git tree IDs. Both runs used the M3 Pro on Darwin 27.2.0,
Rust 1.88.0, Python 3.14.4 and nice level 12. The [first](results/short-apple-layout-a.txt)
and [second](results/short-apple-layout-b.txt) layout reports each
matched 85,527,647 bytes. [Callback A](results/short-apple-replay-a.txt)
and [callback B](results/short-apple-replay-b.txt) each matched
27,341,868 bytes. Both [allocation](results/short-alloc.txt) and
[guest](results/short-guest.txt) reports were identical to the Linux
records at every row.

Use paired median layout changes in microseconds, with paired MAD
in parentheses. A negative change means less time. Keep both
captures to show the variability of small workloads.

| Workload | Width | First change (MAD) | Second change (MAD) |
| --- | --- | --- | --- |
| Index | 1,024 | +0.73 (0.81) | −0.65 (1.10) |
| Guide | 320 | −0.83 (0.12) | −0.27 (0.13) |
| Color | 320 | +0.04 (0.19) | −0.15 (0.08) |
| Short Latin | 320 | −0.54 (1.81) | −0.33 (0.23) |
| 1,000 nodes | 1,024 | +5.96 (4.23) | +4.15 (1.10) |
| 1,000 nodes | 320 | +5.17 (0.60) | +3.79 (0.25) |
| Combining marks | 2,048 | −8.31 (3.69) | −4.21 (4.02) |

Measurement alone took 4.7–7.0% less time for index, guide and color.
The narrow guide improved in both full layouts. Other ordinary pages
were mixed. The repeated one-letter workload saved 47.8–50.6% in
measurement yet took 4.4–7.3% longer in full layout. Its increase
exceeded the paired MAD in all four comparisons. Treat the mechanism
as a font and fuel improvement. Keep the 1,000-node regression open.

### Integrated comparison

From `d4e4da3` run `nice -n 12 sh benchmarks/short-layout.sh 070da2c d4e4da3 native`.
This includes the new CSS features. Compare [inputs](results/short-integrated-inputs.txt),
[layout A](results/short-integrated-layout-a.txt), [layout B](results/short-integrated-layout-b.txt),
[replay A](results/short-integrated-replay-a.txt) and [replay B](results/short-integrated-replay-b.txt).
No other project compilation ran on this Mac during the measurements.
Each capture preserved the original 85,527,647 full output bytes and
27,341,868 replay bytes. The same 22 allocation rows matched exactly.

At 320 px, index changed by −2.00 and +0.10 µs, guide by −0.10 and
+0.19 µs and color by −0.06 and −0.02 µs. For the 1,000-node control
layout rose by 6.69 and 5.98 µs at 320 px and 7.35 and 6.56 µs at
1,024 px. The 100,000-node narrow layout rose by 675 and 428 µs.
All six increases exceeded their paired MAD. Keep the row traversal
regression open and recheck on an independent candidate. These
measurements do not isolate a single cause or show a general page
speed improvement.

The [block edge study](row-cost.md) uses the integrated engine as
its baseline. Compare the Linux and Apple Silicon runs independently.
