# Offline rendering baseline

The [M4 page cost study](page-cost.md) measures fresh interpreter
processes independently of this native M6 baseline.

The [cascade comparison](cascade.md) times style computation on the
three reader pages, themed documentation and repeated rows. It checks
resource callbacks and complete output before collecting paired samples.

The [joined line study](line-speed.md) compares layout separately,
including long paragraphs that the single-character rows cannot model.
From revision 0.80-line-speed.1 these native examples use one fresh
measurement callback per layout. The [positioning comparison](metrics-speed.md)
uses that callback on both sides. Historical results use their original builds.

The [short line comparison](short-layout.md) checks ordinary pages,
repeated rows and a short Latin paragraph alongside the longer controls.
It separates full layout from replay of the same font calls.
The [block edge study](row-cost.md) repeats those controls against the
integrated build and measures variation between row layouts.

The [styled setup comparison](flow-cost.md) measures work before
placement separately from the same ten full layout controls.
The [nested placement study](nested-cost.md) varies wrapper depth
and output size and compares guest fuel with native allocation requests.

Run from a clean checkout on a quiet Linux machine with Rust 1.88, cached
locked dependencies, GNU time at `/usr/bin/time`, coreutils and procfs.
The [runner](run.sh) checks [all fixture hashes](../tests/fixtures/SHA256SUMS)
and builds only the release example offline. Keep other builds and benchmarks
idle. Store output under ignored `target/` so it cannot dirty the checkout.

```sh
mkdir -p target
sh benchmarks/run.sh > target/offline.txt
```

Use `sh benchmarks/run.sh 0 1` for a quick correctness check. Optional
arguments are warm-ups (0–10) and measured samples (1–100), in that order.
Defaults are three and twenty per case. For a single case after building,
run `target/release/examples/offline color 3 20`. This omits environment
and memory capture. Reject incomplete reports, failures and dirty runs
as baselines. The full report must end in `# complete`.

## Workload

The [example](../crates/engine/examples/offline/main.rs) accepts only six
cases. It runs the styled path on all three Field Notes pages, including
`index` and `guide` where the native reader may use built-in layout.
`color` uses compiled CSS and PNG, JPEG and GIF resources. The missing
image uses alternative text. No lookup leaves memory. The other cases
use project-authored [generated HTML](../crates/engine/examples/offline/fixtures.rs)
with 1,000, 10,000 and 100,000 nodes. Six fixed nodes include the document,
html, head, style, CSS text and body. Each extra block contains one text
node. Repeated single-character rows exercise large trees with little
glyph variety. They are not a model of real browsing.

## Measurements

Each case gets one process. Every iteration starts with available bytes,
fresh styles, decoded image storage, pinned faces and an empty mask cache.
The process and OS caches can warm across iterations. The first iteration
supplies a reference RGBA frame retained for exact comparison. The checks
also cover expected tree, style and link counts, ink, image presence,
linked background, alternative text, synthetic geometry and narrow reflow.
A mismatch stops the run. No navigation, profile, worker or network code runs.

- Lines beginning with `#` contain metadata or column headings. Record
  revision, fixture manifest digest, release toolchain, viewport, machine,
  load and available power information alongside the observations.
- Raw rows have phase `warmup` or `sample`, a one-based iteration and wall
  times in nanoseconds. The first six stages partition `frame_ns` from HTML
  decode through the first opaque 1024 × 480 CPU frame at scale 1. CSS
  includes matching and cascade. Images includes empty store setup on pages
  without images. Fonts includes painter creation. Layout includes text
  measurement and display list emission. Small intervals include timer noise.
- `resize_ns` measures full layout at 320 CSS px on the same tree and
  assets, without repaint. `derived_resize_nodes` counts reachable nodes
  through the first hidden element on each branch, using computed styles
  outside the timer. It predicts visits under current full layout.
  Direct engine counters are unavailable.
- Summary rows give the sample count, median and unscaled median absolute
  deviation for each stage, excluding warm-ups. The midpoint of the two
  middle values defines an even median. Sum stages within an iteration
  only. Their separate medians need not add to the median frame time.
- GNU time reports peak process RSS in KiB and total user and system CPU
  seconds per case. These include setup, warm-ups, two scenes, the reference
  frame, checks, output and teardown. RSS includes allocator retention and
  resident mappings. It cannot attribute allocations to individual stages.

This is a single-build baseline. Cold launch, presentation, input latency,
IPC and paired changes are unavailable. Follow [Comparing builds](../docs/verification.md#comparing-builds)
for alternating pairs, noise controls and sample requirements before
reporting changes. No speed threshold or milestone pass follows from a run.

## Replay a default run

From the repository root, verify the recorded [first](results/linux-258b29d-a.txt)
and [second](results/linux-258b29d-b.txt) shared Linux runs. Use the full
expected source revision, obtained independently of the report.

```sh
python3 -B benchmarks/test_native.py
python3 -B benchmarks/native.py 258b29dc6c6c9a90577195e3be196e5885a63ea9 benchmarks/results/linux-258b29d-*.txt
```

[Replay](native.py) checks case order, fixture sizes, geometry, iteration
sequence, the six-stage frame partition, all median and MAD values, RSS
units and completion. It handles the default six cases with 3 + 20 runs
only. Replay detects reporting errors. It cannot authenticate a timing
file or replace the example's pixel checks.

For [Apple Silicon](native-mac.py), copy both Python scripts into ignored
`target/` in a clean checkout of that measured revision. Keep the operating
system and toolchain unchanged between repetitions. The source tree check
also works with a matching staged archive. Measure from its root.

```sh
export RUSTUP_TOOLCHAIN=1.88.0-aarch64-apple-darwin
for run in a b
do
    nice -n 15 python3 -B target/native-mac.py > "target/mac-258b29d-$run.txt" || exit 1
done
```

Darwin time reports bytes for the whole process. Each case uses its own
process as on Linux. Compare neither clock times nor RSS across the two
platforms. See [ADR 106](../docs/decisions/106-native.md).

## Retained viewport

The [paired paint study](paint-work.md) includes an [Apple Silicon comparison](paint-work.md#apple-silicon-replay). It holds both scenes
fixed and measures CPU replay on the same six workloads.
The [frame viewport follow-up](paint-index.md) checks repeated setup,
allocation requests and overlapping layers on Linux.

On Linux with the dependencies above, use a clean checkout and run

```sh
mkdir -p target
python3 -B benchmarks/test_viewport.py
cargo test --release --locked --offline -p engine --example viewport
python3 -B benchmarks/viewport.py --capture >target/view-a.txt
python3 -B benchmarks/viewport.py --capture >target/view-b.txt
python3 -B benchmarks/viewport.py target/view-a.txt
python3 -B benchmarks/viewport.py target/view-b.txt
```

[ADR 117](../docs/decisions/117-viewport-cost.md) defines the retained
state, warm-up policy, checks and exclusions. The [runner](viewport.py)
validates all 618 cycles, including order, fixture work counts and the
resize partition. The last column repeats the same process peak for
each stage. Never add those values together.

### Linux at `1d2d61b`

The two clean runs on December 22 used one four-CPU VM. Entries below
give milliseconds in [A](results/viewport-1d2d61b-a.txt) and
[B](results/viewport-1d2d61b-b.txt), in that order. Each process measured
100 cycles after three warm-ups. The total is the median of the individual
resize durations. Replaying either file also reports each stage's median
absolute deviation, p95 and the process peak RSS.

| Case | Scroll median | Resize layout median | Resize paint median | Total resize median | Total resize p95 |
| --- | --- | --- | --- | --- | --- |
| index | 0.394 / 0.437 | 0.193 / 0.216 | 0.278 / 0.318 | 0.510 / 0.554 | 12.574 / 8.968 |
| guide | 0.400 / 0.414 | 0.096 / 0.098 | 0.272 / 0.288 | 0.373 / 0.392 | 9.469 / 10.450 |
| color | 0.486 / 0.527 | 0.118 / 0.127 | 0.227 / 0.239 | 0.348 / 0.377 | 11.799 / 15.659 |
| 1000 | 0.182 / 0.173 | 0.259 / 0.234 | 0.067 / 0.064 | 0.341 / 0.306 | 29.957 / 15.683 |
| 10000 | 0.349 / 0.342 | 6.909 / 7.393 | 0.206 / 0.212 | 7.469 / 8.335 | 44.164 / 79.995 |
| 100000 | 3.933 / 5.889 | 78.707 / 127.922 | 3.219 / 5.156 | 82.502 / 139.242 | 340.720 / 460.619 |

On the 100,000-node tree both runs spent most of the resize interval
in layout. The derived traversal covered 99,998 nodes. Both display
lists had 99,994 items. Process peak RSS was 110.94 and 110.81 MiB,
including the retained reference scenes and buffers. This synthetic
document exceeds the signed worker input limit.

The one-minute loads ranged from 11.52 to 17.79 at the run boundaries.
The 100,000-node resize MAD was 32.11 and 76.12 ms. Treat these as
observations under contention. Further comparisons require a quiet
target and alternating builds. No performance threshold follows here.

## Viewport allocation requests

On Linux with Rust 1.88.0 and the locked dependencies cached, use a
clean checkout. Run the [allocation example](../crates/engine/examples/viewport-alloc/main.rs)
separately from timing. The [runner](viewport_alloc.py) checks the fixture
hashes, builds offline with one job and launches the six cases sequentially.

```sh
mkdir -p target
export RUSTUP_TOOLCHAIN=1.88.0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1
cargo test --offline --locked -p engine --example viewport-alloc -- --test-threads=1
cargo test --release --offline --locked -p engine --example viewport-alloc -- --test-threads=1
python3 -B benchmarks/test_viewport_alloc.py
python3 -B benchmarks/viewport_alloc.py --capture >target/alloc-a.txt
python3 -B benchmarks/viewport_alloc.py --capture >target/alloc-b.txt
python3 -B benchmarks/viewport_alloc.py target/alloc-a.txt
python3 -B benchmarks/viewport_alloc.py target/alloc-b.txt
```

[ADR 119](../docs/decisions/119-viewport-alloc.md) defines the counters.
Each row contains calls and requested bytes for scroll, layout and repaint,
in that order. Replay checks the fixed work and all 618 rows, computes
total resize within each cycle and reports the first warm-up beside the
steady minimum, median and maximum. Reject a missing completion marker,
a failed capture or a dirty checkout. Keep both raw runs.

### Allocation results at `55a7df0`

[Run A](results/viewport-alloc-55a7df0-a.txt) and
[run B](results/viewport-alloc-55a7df0-b.txt) on December 22 used the
unchanged engine and fixtures from `08164df` on x86_64 Linux, glibc 2.39
and Rust 1.88.0. Every count matched across runs. All 100 steady samples
per case matched within each run, so the minimum, median and maximum
coincide. Warm-ups two and three also matched those values.

Each cell gives **calls / requested bytes**. First means the first cycle
after a top paint. Layout was identical on every cycle. Across all six
cases, steady scroll took one request for 1,966,080 bytes and steady
repaint one for 614,400 bytes, exactly the respective RGBA frame sizes.

| Case | First scroll | Resize layout | First resize repaint | Steady resize total |
| --- | --- | --- | --- | --- |
| index | 450 / 2,391,604 | 1,389 / 160,799 | 179 / 846,984 | 1,390 / 775,199 |
| guide | 1 / 1,966,080 | 672 / 80,263 | 160 / 796,185 | 673 / 694,663 |
| color | 209 / 2,157,484 | 787 / 114,700 | 131 / 750,539 | 788 / 729,100 |
| 1000 | 1 / 1,966,080 | 1,513 / 886,321 | 1 / 614,400 | 1,514 / 1,500,721 |
| 10000 | 1 / 1,966,080 | 15,021 / 10,795,141 | 1 / 614,400 | 15,022 / 11,409,541 |
| 100000 | 1 / 1,966,080 | 150,027 / 97,742,797 | 1 / 614,400 | 150,028 / 98,357,197 |

The largest generated page exceeds the signed worker input limit.
These synchronous Rust counts include the full requested size of each
reallocation. They cannot establish peak or retained bytes, time spent
in allocation, or the effect of any proposed optimization.

### Block layout storage

[ADR 120](../docs/decisions/120-layout-storage.md) changes scratch storage
within a single layout. On December 22, 2026, the same x86_64 Linux VM
ran two clean release captures per revision with Rust 1.88.0, glibc 2.39,
one build job and the same fixture manifest. Use the commands above
on each revision in a clean checkout. Replay all four files.

- Baseline `d9835dd` [A](results/viewport-alloc-d9835dd-a.txt) and
  [B](results/viewport-alloc-d9835dd-b.txt)
- Reuse `931f4ff` [A](results/viewport-alloc-931f4ff-a.txt) and
  [B](results/viewport-alloc-931f4ff-b.txt)

Each row gives **calls / requested bytes** for layout at 320 px.
Every cycle, including all three warm-ups, returned the same pair for
a given case and build. The minimum, median and maximum over the 100
steady cycles in each process coincide.

| Case | Baseline | Reuse | Reduction |
| --- | --- | --- | --- |
| index | 1,389 / 160,799 | 1,343 / 142,303 | 46 / 18,496 |
| guide | 672 / 80,263 | 650 / 70,215 | 22 / 10,048 |
| color | 787 / 114,700 | 753 / 100,428 | 34 / 14,272 |
| 1000 | 1,513 / 886,321 | 521 / 536,369 | 992 / 349,952 |
| 10000 | 15,021 / 10,795,141 | 5,029 / 7,277,189 | 9,992 / 3,517,952 |
| 100000 | 150,027 / 97,742,797 | 50,035 / 62,544,845 | 99,992 / 35,197,952 |

Compare rows by case, phase and iteration, including warm-ups two and
three. Require identical workload headers, scroll and repaint counts and
bytes, and no increases in either layout column. All rows passed. The
resize total fell by the same amount as layout in every case. The flat
generated trees contain one short word per block. Text and scene output
still allocate, and longer blocks can exceed the reuse bound.

For an independent output check, build the [comparison probe](compact-edges.md#reproduction)
on these two revisions. Run its `compare` function on all twelve cases,
omitting the timing and RSS steps. The [progress log](../docs/progress.md#block-layout-storage)
also records the 480-row comparison. Captures were sequential. There
is no timing comparison, live heap measurement or signed worker result.

[Apple Silicon replay](apple.md) repeats the workloads and reports
the target results independently of the Linux timing runs.

## Recorded observations

See [calculated style memory](style-memory.md) for a separate paired
Apple Silicon comparison using the same release example. The
[compact edge comparison](compact-edges.md) measures Linux processes
with visible and hidden trees at three calculation densities.

Two sequential runs on the same Linux VM at `6c96917` are preserved
in [A](results/linux-6c96917-a.txt) and [B](results/linux-6c96917-b.txt).
The [log](../docs/progress/2026-12-21-measurement.md#linux-rendering-baseline) summarizes the
dispersion and shared-host limitations. Both used the default counts.
