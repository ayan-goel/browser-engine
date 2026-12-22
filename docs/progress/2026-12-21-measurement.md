# Rendering measurements

## M6 offline performance evidence

Integration added the six example tests to `make check`. They passed with the
combined Rust 1.88 engine on Linux. The original measurements refer to the
benchmark branch revision retained in this merge.

### Linux rendering baseline

**2026-12-21 · 0.6-safety.2 · G4, V03 · Partial M6**

Ran `sh benchmarks/run.sh` twice in series on clean release build `6c96917`
with Rust 1.88.0 on Linux x86_64. Three warm-ups and 20 measurements per
case per run. [Run A](../../benchmarks/results/linux-6c96917-a.txt) showed
substantial spread, so [run B](../../benchmarks/results/linux-6c96917-b.txt)
repeated the identical build. Keep both sets separate to expose drift.
Frame columns show median milliseconds with unscaled MAD in parentheses.
Resize columns show median layout milliseconds. Peaks cover the entire
process per case including the validation frame and both scenes.

| Case | Frame A | Frame B | Resize A / B | Peak RSS KiB A / B |
| --- | ---: | ---: | ---: | ---: |
| index | 6.650 (1.083) | 5.250 (0.239) | 0.522 / 0.501 | 7,756 / 7,640 |
| guide | 6.092 (1.020) | 4.017 (0.157) | 0.371 / 0.240 | 7,632 / 7,636 |
| color | 4.454 (1.271) | 3.172 (0.230) | 0.299 / 0.225 | 7,444 / 7,584 |
| 1000 | 0.594 (0.077) | 0.496 (0.016) | 0.111 / 0.107 | 10,056 / 9,924 |
| 10000 | 5.955 (0.725) | 5.106 (0.197) | 1.977 / 1.695 | 16,516 / 16,364 |
| 100000 | 66.403 (4.949) | 55.500 (3.637) | 34.543 / 28.472 | 91,540 / 91,360 |

All 276 iterations passed output checks. An independent calculation from
the raw rows confirmed each frame equaled its six stages, all 96 stage
summaries excluded warm-ups and all 12 process reports included positive
RSS. No failures, timeouts, crashes or skips. No network calls in this path.
The shared VM reported one-minute load averages of 4.78–5.47 on four CPUs
and no power governor. Differences between runs indicate variability at
one revision. No speed claim, regression threshold or p95. Next, repeat
under controlled load on target hardware with alternating builds, instrument
actual traversal and allocation counts and measure native input latency.
No Mac, paired comparison or full workspace checks here. M6 remains open.

### Offline benchmark

**2026-12-21 · 0.6-safety.1 · G4, V03 · Partial M6**

Added a [release example and Linux runner](../../benchmarks/README.md) without
changing engine behavior or dependencies. One process per case isolates
peak RSS while serial iterations warm the process. A process per sample
would lose that steady state. Retaining a reference frame costs 1,966,080
bytes but permits exact comparisons without timing the comparison. Fresh
document caches keep paint results independent of prior documents. Reusing
the DOM for narrow layout isolates resize work. Derive expected layout visits
from hidden subtrees to keep instrumentation out of the engine. This cannot
detect repeated visits. The flat generated trees keep depth and glyph variety
constant at the cost of workload diversity.

Linux x86_64, Rust 1.88.0. Tests first failed on the missing example API.
All six [example tests](../verification/rendering.md#offline-rendering-baseline) passed
in debug and release, including exactly 100,000 nodes, refusal of one more
and detection of one changed channel. The release smoke run with zero warm-ups
and one sample completed all six cases. The largest input was 600,039 bytes
and emitted 99,994 items. Zero samples failed without a completion marker.
Engine formatting, strict locked offline all-target Clippy, shell syntax,
the single-engine guard and all 16 fixture hashes passed.

Next, collect a clean release baseline. No paired builds, target hardware,
native workflow, workspace-wide checks or M6 acceptance in this slice.
