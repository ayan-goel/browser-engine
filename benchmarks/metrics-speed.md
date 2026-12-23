# Positioned line prefixes

[ADR 173](../docs/decisions/173-metrics-speed.md) compares the M6
normal-flow callback in `e06f0ca493405c16ad9dfba0541b113a81b50838`
against the candidate. The `crates/engine/src` Git trees identify
the base `ca9b03dc8a2833fd3fa1afd311f42a70ad0d3742` and the candidate
`73f14cd3bc61c408200f8ca28611535ee358c4f9`.

## Reproduction

Run from the candidate checkout using Rust 1.88.0, cached locked crates
and Python 3.10 or newer. On Apple Silicon use
`RUSTUP_TOOLCHAIN=1.88.0-aarch64-apple-darwin` and
`nice -n 15 sh benchmarks/line-speed.sh e06f0ca HEAD`. On Linux run

```sh
export RUSTUP_TOOLCHAIN=1.88.0
sh benchmarks/line-speed.sh e06f0ca HEAD
python3 -B benchmarks/test_paint_work.py
```

The first output line names the scratch directory. Keep `inputs.txt`,
`a.txt`, `b.txt` and `candidate/alloc.txt`. Require
`base=line_measure candidate=line_measure` in the inputs. Only the
[original comparison](line-speed.md#reproduction) with `59ba4df` uses
the former per-call closure. The same compiler arguments select the
callback in the separate allocation probes. Do not mix the old
baseline into these samples. The Python tests check retained reports.

## Profile before the change

Repeat the [Linux profile](line-speed.md#reproduction) on the new
runner's base directory **without** `--cfg baseline`, using
`'marks 180' 'latin 300' 'mixed 250'` for the case and cycle counts.
The [100 Hz flat profiles](results/metrics-profile-e06f0ca.txt)
include setup, reference checks and both widths. On Marks, positioning
took 48.78% of executable samples and glyph lookup 37.81%. Latin spent
20.00% in ordinary measurement and 25.71% committing words. Mixed spent
39.13% in the table extension and 15.22% looking up glyphs. Inlining,
short runs and unsampled library work limit attribution.

## Paired observations

Use the [same ten inputs](line-speed.md#work) and [probe](line-speed.rs).
Compare both complete scenes and focused 480-row RGBA buffers before
timing. Require cancellation, recovery and agreement with ordinary
measurement. Keep the DOM, images, styles and faces. Time a fresh
callback and layout at 2,048 px (1,024 for the six controls) followed by
320 px. Exclude setup, painting, comparison and final scene drop. Each
capture drops three warm-ups and alternates the starting process over
20 pairs. Subtract within each pair to reduce drift. Use the median and
unscaled median absolute deviation (MAD) to reduce outlier influence.
Keep all pauses in the raw observations.

[Capture A](results/metrics-speed-a.txt) and [capture B](results/metrics-speed-b.txt)
ran December 22, 2026 on a shared four-vCPU Xeon Platinum 8559C VM,
Ubuntu 24.04.5, Linux 6.8.0-147-generic x86-64, Rust 1.88.0 and Python
3.12.3. One-minute load ranged from 7.86 to 8.75. Other builds were
active and power settings unavailable. Both runs matched 82,945,473 bytes.
The table reports Marks in milliseconds with MAD in parentheses.

| Width | Run | Base | Candidate | Paired change |
| --- | --- | --- | --- | --- |
| 2,048 | A | 16.431 (3.867) | 0.394 (0.123) | −14.723 (3.892) |
| 2,048 | B | 8.229 (0.490) | 0.346 (0.027) | −7.878 (0.491) |
| 320 | A | 2.546 (0.828) | 0.295 (0.027) | −2.123 (0.715) |
| 320 | B | 1.687 (0.060) | 0.289 (0.032) | −1.365 (0.130) |

Narrow mixed text saved 1.292 and 0.648 ms within pairs. Narrow Latin
changed by +0.122 and −4.896 ms. Narrow color rose by 1.72 and 3.44 µs.
Narrow Limit rose by 1.260 and 0.092 ms. All eight differences were
smaller than their paired MADs. The single-letter 100,000-node control
swung from −57.873 to +18.916 ms at 1,024 px. It cannot reuse a prefix.

The [allocation rows](results/metrics-alloc.txt) matched across builds
at all 20 intervals. Wide Marks used 2,007 calls and 455,180 requested
bytes on each build. Both probes retained the same inline key bound.
Paragraph process peak changes ranged from −100 to +72 KiB, including
setup and comparisons. The [counter](../docs/decisions/119-viewport-alloc.md)
excludes stack usage and allocator rounding. Neither observation measures
live heap or worker headroom.

## CPU affinity replay

To limit migration noise, reuse the same binaries with the driver and
both probes pinned to Linux logical CPU 3. Set `dir` to the scratch
directory printed by the runner and repeat twice.

```sh
taskset -c 3 python3 -B benchmarks/line-speed.py "$dir/base/probe" "$dir/candidate/probe"
```

[Replay A](results/metrics-pinned-a.txt) and [replay B](results/metrics-pinned-b.txt)
matched the same 82,945,473 bytes per capture. One-minute load ranged
from 11.76 to 13.61. Affinity cannot prevent VM preemption. The table
reports within-pair changes in milliseconds with MAD in parentheses.

| Input | Width | Replay A | Replay B |
| --- | --- | --- | --- |
| Marks | 2,048 | −7.954 (0.253) | −10.387 (3.491) |
| Marks | 320 | −1.395 (0.058) | −1.313 (0.220) |
| Mixed | 320 | −1.005 (0.618) | −3.818 (14.596) |
| Latin | 320 | +0.052 (0.552) | −0.540 (0.582) |
| Limit | 320 | −0.677 (1.618) | +0.030 (0.303) |

Marks improved at both widths in all four captures. Narrow Mixed
improved consistently but only one median change exceeded its MAD.
Narrow color changed direction from the unpinned runs. Narrow index
and 1,000-node medians rose in all four captures by less than each
paired MAD. Short controls remain inconclusive. No general speed,
tail latency, guest speed, signed worker or target hardware claim.

## Guest correctness controls

The [v4 probe](metrics-guest.py) uses the original module, the existing
[native reference](page-reference.rs) and the 500-million fuel budget.
Use ordinary release builds. From the Linux checkout run

```sh
sh tests/module.sh
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
cargo build --offline --locked --release -p protocol --lib
cargo build --offline --locked --release -p isolator --features embedded --bin isolated-renderer
rustc --edition=2024 -O -D warnings benchmarks/page-reference.rs \
    -L dependency=target/release/deps --extern protocol=target/release/libprotocol.rlib \
    -o target/metrics-reference
python3 -B benchmarks/metrics-guest.py target/release/isolated-renderer target/metrics-reference
```

Require byte equality on the Marks workload, stacked marks, a shorter
Latin paragraph at both widths and three unbreakable words at 320 px.
The last group exercises 4,095–4,097 scalars before composition.
Only the final case may return a 32-byte layout refusal. These controls
check correctness, independently of the two-build timing study.

## Apple Silicon comparison

Use the candidate at `b268255` with the command above, comparing against
`e06f0ca` and selecting `line_measure` for both. The [first](results/apple-metrics-a.txt)
and [second](results/apple-metrics-b.txt) captures on an M3 Pro with
macOS 27.2.1 contain six metadata lines before the runner output. Each
matched 82,945,473 scene and frame bytes. The [20 allocation rows](results/apple-metrics-alloc.txt)
matched both builds and the Linux record.

Changes below are candidate minus baseline in microseconds, median
of 20 alternating pairs after three warm-ups, with paired MAD in
parentheses. Pairing reduces local drift. MAD shows how much the
individual changes varied without assigning a pass threshold.

| Case | Width | First change (MAD) | Second change (MAD) |
| --- | --- | --- | --- |
| Combining marks | 2,048 | −2,673 (17) | −2,708 (42) |
| Combining marks | 320 | −458 (16) | −476 (9) |
| Mixed | 2,048 | −35 (4) | −38 (11) |
| Mixed | 320 | −295 (5) | −303 (12) |
| Latin | 2,048 | +8 (9) | +12 (7) |
| Latin | 320 | −8 (7) | −4 (5) |
| 100,000 rows | 1,024 | +198 (797) | +671 (577) |
| 100,000 rows | 320 | +38 (191) | +525 (319) |

Combining text at 2,048 px fell from 2.80–2.83 ms to 0.12–0.13 ms.
Short controls including index and guide generally slowed. On the
100,000-row case the direction repeated but the first change was smaller
than the paired MAD in each width. The optimization targets joined
text. These two runs do not establish a general improvement on short
rows or in the combined renderer. Keep those controls in future runs.
