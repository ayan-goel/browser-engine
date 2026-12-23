# Nested scene placement

[ADR 181](../docs/decisions/181-nested-cost.md) compares
`0428ff9c73c883b50013d36fbd5e7b59f60639a6` and revision
0.83-nested-cost.1. The engine source trees are
`6407597baf5b2e8bf808e4048f6e5f66fc79f1d8` and
`2bcb2957b2571ce9c68e6fab440285a7f9d902e8`.

## Reproduction

From the isolated placement revision with both revisions local, locked crates
cached, Rust 1.88.0, the wasm32-unknown-unknown standard library and
Python 3.10 or newer, run

```sh
git worktree add --detach ../nested-placement-study 77068006ccf16d6c80921b40ea68fbbaddec315c
cd ../nested-placement-study
export RUSTUP_TOOLCHAIN=1.88.0
nice -n 12 sh benchmarks/nested-cost.sh HEAD
```

Run `python3 -B benchmarks/test_paint_work.py` from the integrated
checkout to include the later Apple results. Keep the separate study
checkout for timing. The combined line-height change affects both the
engine and isolator tests. Running the study there would mix changes
and fail its input comparison.

On Apple Silicon use the matching aarch64-apple-darwin toolchain and
the same command. Append `native` after the revision to omit guest
builds and measurements. The [runner](nested-cost.sh) creates separate
local source archives and compiles the same release probes against
each engine. It uses one Cargo job, offline and locked. Both cost
workers use the checkout's interpreter with different embedded release
modules. Keep the printed report directory under target. It contains
toolchain and tree IDs, raw runs, counts and, for a full run, guest
costs. Build directories are temporary.

## Workloads

The [generator](nested-input.rs) emits 128, 512 or 2,048 block links
with backgrounds, unique IDs and one letter each. Each row has a
20 px line height. Case names give the wrapper kind, repetitions and
row count. Compare one, 32 and 128 nested grids with 512 rows and
vary the row count at 128 levels. The offset variant adds 0.25 px
vertical and 0.5 px horizontal padding on each side at each level.
The prefix variant puts one text row before each nested scene. Inline
uses inline blocks. Table uses an inline table, row and cell. Mixed
adds a flex line, grid and block inside each such cell. Its 32
repetitions use 192 wrapper elements. All generated inputs fit the
64 KiB window. Six [ordinary controls](line-speed.md#work) separately
cover index, guide, color and 1,000, 10,000 and 100,000 nodes.

The [probe](line-speed.rs) checks both trees' full scene descriptions
and focused RGBA at 1,024 and 320 px with a 480 px viewport. Check
height, every row's target, text position and paint index before timing.
Cancel partway through paint, recover on the same painter and require
a cold painter to return identical bytes. Separately measure callback
counts and input bytes with full positioning and require equal scenes.
The [driver](nested-cost.py) uses the [paired schedule](paint-work.py).
Each resident process holds the parsed document, styles, decoded images
and font faces. Time a new layout callback and all placement at the
wide then narrow width. Exclude setup of the retained inputs, paint,
validation and destruction of the final scenes.

Drop three warm-ups. Alternate which process goes first across 20
pairs to balance drift. Keep all measured samples and report medians
with unscaled median absolute deviations (MAD) to limit sensitivity
to pauses. Subtract baseline from candidate within each pair before
summarizing. A separate process with the synchronous [allocation counter](../crates/engine/examples/viewport-alloc/counter.rs)
counts requests in the same interval, charging full reallocation sizes.
Compare both count captures exactly. Linux VmHWM and Darwin time
peaks cover the complete timing process including setup and reference
scenes. Neither cumulative requests nor process peaks measure live
scene memory.

For each generated page plus index and guide send the same v4 packet
to both native references and both isolated workers. Request the
320 × 96 band at offset 43 (2,603 after the prefix rows), mask zero.
Require a complete native reply, equal across revisions, and compare
every returned guest byte with it. Restrict expected baseline fuel
stops to the two identified inputs and require no output on a stop.
Each guest has the ordinary 500 million fuel and 192 MiB linear memory
limits and a five-second process timeout. Repeat all operations in fresh
processes and require identical fuel, memory and result sizes. Run
[boundary, mask and fixed observation checks](../docs/verification/rendering.md#nested-scene-placement)
separately.

## Paint and depth controls

On Linux the release modules from the original worktree before and
after the change had SHA-256 digests
`582a29cff3367bc2c109d641fa1a756b8474ac62a37c2ac66f9844a8da930b55`
and `a57569b46ef27ac833c4fb7acd246f5a6fe3e359d89a4e94893e64ac8d77dd5e`.
Use the [complete paint procedure](flow-cost.md#guest-paint-diagnostics)
in release with the [same HTML](../crates/isolator/src/checkpoint.rs),
operation 1/32/32 and no extra resources. Repeat with the
[nested grid depth case](../crates/isolator/tests/grid.rs), also
using operation 1/32/32. Every reply matched across builds. Each
memory reading was the same on both builds.

| Control | Base fuel | Candidate fuel | Linear bytes | Equal reply bytes |
| --- | --- | --- | --- | --- |
| Complete v2 | 6,503,556 | 6,470,660 | 5,373,952 | 307,266 |
| Complete v4 | 6,504,440 | 6,471,544 | 5,373,952 | 307,266 |
| One grid | 6,834,978 | 6,803,182 | 4,128,768 | 49,198 |
| 253 grids | 29,071,652 | 28,464,190 | 4,521,984 | 49,198 |
| 254 grids | 29,162,226 | 28,552,478 | 4,521,984 | 49,198 |
| 255 grids, document refusal | 1,605,035 | 1,605,035 | 3,997,696 | 32 |

The complete paint cases consume 32,896 fewer fuel units each despite
having no nested workload. Treat fuel as a whole-module observation.
The [two fixed pauses](../docs/decisions/071-paint-checkpoint.md)
at 6,050,000 and 6,055,000 both failed with Output in debug and
release. The unchanged diagnostics reported 27,840 then 60,480 pixels
for v2 at 6,018,000 and v4 at 6,023,000. Neither diagnostic replaces
its failed check. Recheck on the integrated guest.

## Linux results

Both [capture A](results/nested-a.txt) and [capture B](results/nested-b.txt)
ran December 23, 2026 on one shared Xeon Platinum 8559C VM, Ubuntu
24.04.5, Linux 6.8.0-147-generic x86-64, Rust 1.88.0 and Python 3.12.3.
The runner used the staged candidate tree and nice level 12. One-minute
load ranged from 2.49 to 3.26. No CPU pinning or power control. Both
captures matched all 105,451,827 bytes across 38 scenes and frame
buffers. Work headers including callback counts and lengths matched.
Here are selected 1,024 px layout medians in ms with MAD in parentheses.
The raw captures also give 320 px results.

| Case | Run | Base | Candidate | Paired change |
| --- | --- | --- | --- | --- |
| grid-128-512 | A | 11.67 (2.01) | 1.10 (0.17) | −9.02 (1.62) |
| grid-128-512 | B | 17.98 (4.48) | 1.27 (0.33) | −16.76 (5.83) |
| grid-128-2048 | A | 62.41 (21.36) | 4.96 (1.69) | −58.21 (21.34) |
| grid-128-2048 | B | 73.78 (15.34) | 5.47 (1.46) | −68.77 (15.39) |
| offset-128-512 | A | 11.62 (2.20) | 2.30 (0.69) | −9.05 (2.07) |
| offset-128-512 | B | 9.07 (1.05) | 1.62 (0.17) | −7.30 (1.16) |
| prefix-128-512 | A | 12.96 (1.69) | 2.95 (0.69) | −9.50 (1.13) |
| prefix-128-512 | B | 19.24 (4.83) | 3.32 (1.21) | −12.40 (4.37) |
| inline-128-512 | A | 26.51 (5.38) | 1.60 (0.60) | −25.21 (4.99) |
| inline-128-512 | B | 21.11 (5.37) | 1.04 (0.17) | −16.62 (3.17) |
| table-64-512 | A | 9.99 (3.54) | 2.23 (0.67) | −6.66 (2.89) |
| table-64-512 | B | 9.63 (3.84) | 2.15 (0.65) | −6.77 (2.70) |
| mixed-32-512 | A | 6.75 (0.97) | 1.65 (0.32) | −5.27 (1.07) |
| mixed-32-512 | B | 8.63 (2.51) | 1.95 (0.66) | −6.36 (1.90) |

The 11 cases with more than one wrapper group each saved more time
than their paired MAD at both widths in both runs. A single grid
changed direction between runs. At 100,000 nodes the wide change was
+1.58 ms (14.64) then −5.52 ms (12.91). Ordinary control timings
remain inconclusive. Peak process changes ranged from −408 to +324 KiB.
No peak memory improvement, latency threshold, p95 or Mac result claimed.

### Allocation and interpreter costs

Both passes gave identical [request counts](results/nested-alloc.txt)
and [guest readings](results/nested-guest.txt). Counts were the same at
both widths for each synthetic scene. These are cumulative requested
bytes per layout and whole-operation fuel for the band.

| Case | Base bytes | Candidate bytes | Base fuel | Candidate fuel |
| --- | --- | --- | --- | --- |
| grid-1-512 | 1,831,760 | 1,830,592 | 72,544,800 | 71,822,340 |
| grid-32-512 | 7,980,296 | 2,036,056 | 147,364,113 | 74,719,564 |
| grid-128-128 | 7,126,888 | 1,035,816 | 94,342,816 | 35,220,589 |
| grid-128-512 | 26,604,952 | 2,256,360 | 378,857,977 | 83,497,037 |
| grid-128-2048 | 105,779,352 | 8,152,776 | Exhausted | 278,574,340 |
| offset-128-512 | 26,604,952 | 2,256,360 | 379,170,134 | 99,960,974 |
| prefix-128-512 | 28,594,944 | 2,493,752 | 385,373,692 | 104,296,184 |
| inline-64-512 | 26,308,104 | 1,768,968 | 369,182,632 | 71,790,901 |
| inline-128-512 | 51,210,168 | 2,131,896 | Exhausted | 76,759,090 |
| table-64-512 | 15,197,610 | 2,928,042 | 254,107,882 | 104,822,073 |
| mixed-1-512 | 1,974,036 | 1,475,924 | 78,232,174 | 72,891,151 |
| mixed-8-512 | 5,628,380 | 1,643,484 | 114,426,981 | 76,354,810 |
| mixed-32-512 | 18,010,524 | 2,070,940 | 238,583,251 | 88,297,680 |

At 128 grids, increasing rows fourfold from 512 to 2,048 multiplied
requests from 4,370 to 17,146 and requested bytes by 3.61. The first
128-grid case used 15,295 requests on the base. With offsets it retained
the same allocation savings but used more fuel for translation. With
prefixes each level still rebases and rotates descendants. Multi-item
flex rows still use scratch storage. All 12 ordinary allocation rows
matched, including 50,035 requests for 62,544,845 bytes at 100,000 nodes.

The candidate matched all 15 native frames (1,845,378 bytes per pass).
All 13 completed base frames matched too. The two remaining base guests
exhausted fuel at 499,999,997 and 499,999,963 respectively. They
returned no bytes. The candidate used 8,716,288 and 5,242,880 linear
memory bytes on those cases. No timeouts. The largest guest covered
4,230 nodes and 49,159 bytes of HTML. This does not establish headroom
for all admitted documents.

## Apple Silicon replay

The [first](results/apple-nested-a.txt) and [second](results/apple-nested-b.txt)
captures used the same two engine trees above, at `0428ff9` and
`7706800`, before the line-height change. The private Mac checkout
used Git tree IDs in place of the corresponding commit IDs. Run the
full comparison on an M3 Pro with macOS 27.2.1, Rust 1.88.0,
Python 3.14.4 and nice level 12. Both captures matched 105,451,827
scene and frame bytes each. The following are paired median changes
at 1,024 px in milliseconds with paired MAD in parentheses. Negative
means faster. Keep the same three warm-ups and 20 alternating pairs
as in the Linux study.

| Workload | First change (MAD) | Second change (MAD) |
| --- | --- | --- |
| grid-128-512 | −5.329 (0.009) | −5.543 (0.056) |
| grid-128-2048 | −24.277 (0.041) | −24.855 (0.170) |
| inline-128-512 | −10.870 (0.024) | −11.151 (0.148) |
| table-64-512 | −2.721 (0.008) | −2.777 (0.021) |
| mixed-32-512 | −2.909 (0.006) | −2.932 (0.048) |
| 100,000 nodes | −0.479 (0.343) | −0.060 (0.483) |

At 2,048 rows inside 128 grids the wide median fell from 26.14–26.70 ms
to 1.84–1.85 ms. The second ordinary 100,000-node change was smaller
than its paired MAD. The nested results do not establish a general
speedup on ordinary pages.

All 38 [allocation rows](results/apple-nested-alloc.txt) repeated
exactly on this Mac. The ordinary cases matched Linux. The Mac
requested 152–232 fewer bytes on each nested case in both revisions.
The source of the difference was not isolated. Call counts and byte
savings agreed across platforms for every row. The [guest report](results/nested-guest.txt)
matched Linux byte for byte in both runs, including the two original
fuel stops and all 15 complete candidate frames.
