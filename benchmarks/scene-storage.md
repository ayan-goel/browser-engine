# Scene storage

[ADR 185](../docs/decisions/185-scene-storage.md) revisits the
[extra requests](../docs/progress.md#position-and-float-integration)
after automatic positioning and horizontal floats landed. Measure
storage and guest costs only. No timing, process peak or live heap
claim follows from these counters.

## Reproduction

From the isolated `2ea4fb1` checkout with both earlier
commits local, use Rust 1.88.0 including wasm32-unknown-unknown,
Python 3.10+ and cached locked crates on Linux or Apple Silicon.

```sh
export RUSTUP_TOOLCHAIN=1.88.0
nice -n 12 sh benchmarks/scene-storage.sh HEAD
```

The [runner](scene-storage.sh) archives each engine into a separate
directory, builds offline in release with one job and incremental
compilation off, and checks the common fixture, counter and dependency
inputs. Only the positioning-capable pair builds guests. Their
interpreter dependencies share a target directory. Each cost worker
embeds its own guest and is signed ad hoc on Darwin. The printed
directory under target contains input identities and two complete
reports that must match byte for byte. Temporary builds are removed.
Use the same checkout and command on each host. Run [the regression
checks](../docs/verification/rendering.md#scene-storage) separately.

## Method

Use the original [13 nested and six ordinary fixtures](nested-cost.md#workloads).
The [comparison](scene-storage.py) runs the same [native probe](line-speed.rs)
on all three engines. Compare each complete pair of debug scenes and
focused 480 px RGBA frames at 1,024 then 320 px, including cancellation
and cold replay. Charge layout and its measurement callback with the
[existing counter](../crates/engine/examples/viewport-alloc/counter.rs).
Count the entire new size for a reallocation. Exclude retained inputs,
reference scenes, comparisons, painting and final scene drop. Demand
equal calls throughout, equal ordinary bytes and a reduction against
`475d31b` at each nested width. The older `4acc212` supplies the cost
before both features.

The [mixed probe](scene-storage.rs) uses 32 right floats. Each holds
a fixed parent with an absolute link and a float inside it, followed
by a scrolling absolute sibling. Compare both widths, full scenes,
scroll targets, pixels and every pixel-center hit at 0, 16.5 and
65 CSS px scroll in a 96 px viewport. This workload uses only the
two engines with positioning. The separate [clip test](../crates/engine/src/styled/tests/scene_storage.rs)
sets unequal clips directly on positioned items after float translation.
It checks the expected colors and links at double scale. The layout
does not generate CSS clips for these elements.

For each nested case plus index and guide compare the same 320 × 96
v4 bands as the original study. Add four requests for the mixed
probe at offset 13, one per style mask. Compare both native replies
and both guests exactly, rejecting exhaustion, timeout or refusal.
Record consumed fuel and linear memory bytes. The second run starts
fresh processes to check reproducibility without averaging counters.

## Linux results

On 2026-12-23, Linux 6.8.0-147-generic x86_64, Rust 1.88.0
(`6b00bc388`, LLVM 20.1.5) and Python 3.12.3, both [raw reports](scene-storage-linux.txt)
matched SHA-256 `3df4260d7fd701c36c5dbb0f9285031cf29fa48ee7d148a6a35f3963184c7bb7`.
The three engine source trees, in report order, were

| Revision | crates/engine/src |
| --- | --- |
| 4acc212 | `1cda9c777a7837e7f46a4069d8d2cdd32e3f91ba` |
| 475d31b | `ccc892881e88bef0593004ff08b92d37678a7aff` |
| 0.85-scene-storage.1 | `a73b51fc67611f41257c4b3db948fac17ced9c5b` |

All 19 common streams matched across all three builds, totaling
105,451,827 bytes. Count the stream size once per case since it
covers both widths. All 38 rows matched allocation calls. Ordinary
requests matched exactly. The 26 nested rows requested 64,161,932,
64,587,788 and 64,458,380 bytes in aggregate. This removes 129,408
of the additional 425,856 bytes across these rows. Each width had
the same nested counts and sizes.

| Case | Calls | Added at 475d31b vs 4acc212 | Saved vs 475d31b | Remaining vs 4acc212 |
| --- | ---: | ---: | ---: | ---: |
| grid-1-512 | 4,323 | 224 | 64 | 160 |
| grid-128-2048 | 17,146 | 14,112 | 4,032 | 10,080 |
| inline-128-512 | 3,343 | 52,800 | 16,256 | 36,544 |
| table-64-512 | 6,549 | 43,424 | 14,144 | 29,280 |
| mixed-32-512 | 5,135 | 12,864 | 3,968 | 8,896 |

The three 128-level grid cases saved the same bytes with 128, 512
and 2,048 links. The smaller header affects stored wrapper scenes
even when the number of runs changes. The additional mixed layers
stream matched 1,971,392 bytes. Each width took 964 calls, with
517,908 bytes on the integrated baseline and 513,748 on the candidate.

All 19 guest comparisons matched the 2,337,322 native reply bytes.
Linear memory matched per request. Fuel rose in 12 and fell in seven,
from −44,017 to +128,789 units across requests. The largest relative
increase was 0.108% for grid-128-128. At grid-128-2048 fuel rose from
232,179,804 to 232,308,593 with 8,781,824 bytes of linear memory.
With both style sources enabled the mixed layers used 22,361,628 then
22,365,593 fuel with 4,390,912 bytes. Keep the change for its repeatable
native storage reduction. No general guest speedup is established.

## Complete paint control

After the [partial observations failed](../docs/progress.md#scene-storage),
repeat the [full paint procedure](flow-cost.md#guest-paint-diagnostics)
with the two unchanged operation 1/32/32 requests and the same debug
Wasmi library for both release guests. The Linux module SHA-256 was
`2f98cd7b22908bdffbb7bdaba4a9522a5c1716f393313d30c681ca28c7608e73`
for `475d31b` and
`39360d4646d013d65613c16128c2127b22cb5027d0134f1d5b792764de4459b7`
for the candidate. Two runs agreed exactly, including 5,439,488 bytes
of linear memory and no exhaustion per operation.

| Wire | Baseline fuel | Candidate fuel | Equal reply bytes |
| --- | ---: | ---: | ---: |
| v2 | 6,429,002 | 6,431,174 | 307,266 |
| v4 | 6,432,867 | 6,435,085 | 307,266 |

Complete replies verify final output only. Total fuel cannot identify
the point inside a fill where a worker can be interrupted.

## Apple Silicon replay

The [Mac report](scene-storage-apple.txt) used the three source trees
at `4acc212`, `475d31b` and `2ea4fb1` on an M3 Pro with Darwin 27.2.0,
Rust 1.88.0 and Python 3.14.4. The private checkout used the corresponding
Git tree IDs as archive inputs. Both runs agreed byte for byte.
All three builds produced the same 105,451,827 scene and frame bytes.
The two builds supporting positioning also matched 1,971,392 bytes
for the mixed layers control.

Scene size fell from 152 to 136 bytes. Item size stayed 112 bytes.
For the 32 right floats the candidate requested 513,596 bytes instead
of 517,756, still in 964 calls at each width. The 128-level inline
case used 2,168,240 bytes, down 16,256 from the positioning baseline
and still 36,544 above the older build. A smaller scene header only
partly offsets the cost of positioning and float metadata.

For all 38 common rows, call counts and byte savings matched Linux.
Ordinary byte totals matched. Each nested case used 152–232 fewer
bytes on Mac across all three builds. The source of this constant
per-case difference remains unisolated. The last 19 rows, including
guest fuel and memory, matched the [Linux data](scene-storage-linux.txt)
exactly. Both reports concern the isolated storage change.
