# Styled layout setup

[ADR 179](../docs/decisions/179-flow-cost.md) compares
`67d91f5a5cbffa4290fff8fe2388056454194104` with revision 0.82-flow-cost.1.
The engine source trees are `cc9d73dd5b5d3e4010eab30a2b93fab012af1c65`
and `6aec3e2268d41db86e2615f9e44f76f2ebbae1e7`.
On December 23, 2026 both ran on the same shared four-vCPU Xeon Platinum
8559C VM, Ubuntu 24.04.5, Linux 6.8.0-147-generic x86-64, Rust 1.88.0
and Python 3.12.3. Other builds were active. CPU affinity limits migration,
but does not prevent preemption. Power controls were unavailable.

## Reproduction

Run from the candidate checkout with cached locked crates and Python 3.10
or newer. For [full layout](line-speed.sh) use the existing ten
[workloads](line-speed.md#work), checksums and `line_measure` on both
sides. On Linux also run the [setup diagnostic](flow-setup.sh) with GNU
sed. Keep the first directory each prints, the source tree IDs and both
reports. Keep the full run's `inputs.txt` and `candidate/alloc.txt`.

```sh
export RUSTUP_TOOLCHAIN=1.88.0
taskset -c 2 sh benchmarks/line-speed.sh 67d91f5 HEAD
taskset -c 3 sh benchmarks/flow-setup.sh HEAD
python3 -B benchmarks/test_paint_work.py
```

On Apple Silicon replay the uninstrumented comparison only.

```sh
RUSTUP_TOOLCHAIN=1.88.0-aarch64-apple-darwin nice -n 15 sh benchmarks/line-speed.sh 67d91f5 HEAD
```

The [setup](flow-setup.py) and [layout](line-speed.py) drivers use the
[same retained process schedule](paint-work.py).
Run wide then 320 px. Each process holds its own computed map, faces,
images and references. Drop three warm-ups and alternate the first
process across 20 pairs. Subtract baseline from candidate within each
pair to limit drift. Report medians with unscaled median absolute
deviations (MAD) to show dispersion without discarding pauses.
No regression threshold, p95 or target hardware result.

## Profile before selection

The diagnostic instruments disposable engine copies. Time from flow
construction through the point immediately before the placement walk,
including optional preparation. Print after link compaction. Never use
these outer readings as uninstrumented layout results. For the original
standalone profile, use the base directory of the diagnostic and run
the following under Bash with `dir` set to that directory.

```sh
for name in index guide color 1000 10000 100000; do
    echo "# $name"
    yes layout | head -23 | taskset -c 2 "$dir/probe" "$name" 2>&1 >/dev/null
done
```

Each [group](results/flow-profile.txt) has 50 rows of width, setup ns
and elapsed ns through link compaction. Exclude the first four reference
layouts and six warm-up layouts. At 100,000 nodes setup took 1,096 µs
(MAD 182) wide and 880 µs (89) narrow. Those were 1.79% and 1.67% of
the corresponding outer medians. At 10,000 nodes setup took 37 µs at
either width. On the three authored fixtures the medians were below
0.5 µs, close enough to clock overhead to limit interpretation.

All six controls lack trim, run-ins, tables and atomic roles. Each layout
visited the map once for trimming and once to rule out source binding.
The 1,000, 10,000 and 100,000 node controls have 501, 5,001 and 50,001
computed values. Combining the checks removes exactly that many style
visits per layout. The DOM, line and picture work remains.

## First trial

The [first profile](results/flow-eager-profile.txt) updated separate
run-in and table flags on every value and derived the need for a plan
after the loop (source tree `2dc1d5153cc58fd7ae4cdd40ebbb70364b01ed48`).
At 100,000 nodes the unpaired narrow setup median rose to 1,363 µs
while outer latency more than tripled. Use the paired controls to
reduce sensitivity to load. In [A](results/flow-eager-setup-a.txt) and
[B](results/flow-eager-setup-b.txt), narrow setup at that size still
rose by 235 µs (474) and 240 µs (69). The corresponding full layout
changes in [A](results/flow-eager-a.txt) and [B](results/flow-eager-b.txt)
were +1.58 ms (27.12) and +3.10 ms (10.94). Both captures matched
scenes. The separate allocation probes matched too. This version was
discarded. To reconstruct its loop, replace the `plan` field with
`run_ins` and use `run_ins || tables || atoms` for the plan decision.
Keep the trim line and replace the remaining loop body with

```rust
setup.run_ins |= style.display.is_run_in();
setup.tables |= style.display.is_table();
if style.display.is_atomic() {
    setup.atoms = true;
    setup.auto_atoms |= style.width() == Length::Auto;
}
```

## Conditional role checks

Test the need for source binding first and update detailed table and
atomic flags only on matching roles. The first diagnostic captures
[A](results/flow-setup-a.txt) and [B](results/flow-setup-b.txt) used
the same placement boundary and alternating protocol as the replay below.
The table gives paired changes in µs with MAD in parentheses.

| Nodes | Width | A | B |
| --- | --- | --- | --- |
| 1,000 | 1,024 | −1.005 (0.668) | −0.997 (0.467) |
| 1,000 | 320 | −0.892 (0.783) | −1.115 (0.176) |
| 10,000 | 1,024 | −4.130 (18.179) | −8.627 (32.541) |
| 10,000 | 320 | −9.074 (5.838) | −5.109 (10.424) |
| 100,000 | 1,024 | −462 (216) | −574 (631) |
| 100,000 | 320 | −189 (297) | −199 (2,464) |

A clean diagnostic rebuild and [replay A](results/flow-repeat-a.txt)
and [replay B](results/flow-repeat-b.txt) gave these results in µs.
One-minute load across the four captures ranged from 5.40 to 10.88.

| Nodes | Width | Replay | Base (MAD) | Candidate (MAD) | Paired change (MAD) |
| --- | --- | --- | --- | --- | --- |
| 1,000 | 1,024 | A | 5.29 (0.59) | 4.84 (0.69) | −0.51 (1.06) |
| 1,000 | 1,024 | B | 4.63 (0.56) | 4.26 (0.27) | −0.47 (0.56) |
| 1,000 | 320 | A | 4.10 (0.46) | 2.88 (0.49) | −0.99 (0.65) |
| 1,000 | 320 | B | 3.30 (0.81) | 2.57 (0.35) | −0.82 (0.38) |
| 10,000 | 1,024 | A | 60.45 (17.45) | 45.50 (12.94) | −4.25 (41.01) |
| 10,000 | 1,024 | B | 39.38 (3.44) | 34.95 (3.76) | −6.12 (8.30) |
| 10,000 | 320 | A | 52.87 (12.50) | 37.21 (6.79) | −8.42 (23.27) |
| 10,000 | 320 | B | 37.45 (2.35) | 31.94 (1.58) | −5.51 (3.29) |
| 100,000 | 1,024 | A | 1,350 (135) | 937 (92) | −445 (407) |
| 100,000 | 1,024 | B | 1,408 (112) | 996 (41) | −386 (390) |
| 100,000 | 320 | A | 998 (265) | 875 (138) | +41 (343) |
| 100,000 | 320 | B | 1,224 (360) | 1,062 (207) | +43 (509) |

Narrow setup at 1,000 nodes saved 0.82–1.12 µs in all four captures,
each change larger than its paired MAD. Other generated cases except
narrow 100,000 moved in the same direction, often within their paired
MAD. The narrow 100,000 change reversed sign. Short authored cases
remain inconclusive. Instrumentation, map randomization, interrupts
and the preceding layout can affect these small intervals.

## Full layout

The uninstrumented [A](results/flow-cost-a.txt) and [B](results/flow-cost-b.txt)
captures each matched 82,945,473 bytes of complete scenes and focused
480-row RGBA frames, including the cancellation and recovery checks.
The four text cases used 2,048 and 320 px. The six ordinary controls
used 1,024 and 320 px. Time includes callback creation and placement,
excluding parsing, cascade, decoding, paint, comparison and final scene
drop. One-minute load ranged from 9.29 to 11.88.

Every paired median change was smaller in magnitude than its MAD.
Wide index rose 10.03 µs (48.45) and 6.31 µs (48.30). Narrow 1,000
changed by −1.78 µs (32.44) and +6.86 µs (29.27). Wide 100,000
changed by −8.23 ms (95.37) and +13.85 ms (62.87). No whole-layout
speed claim. Dense mixed pages were tested for correctness only.

All [20 allocation rows](results/flow-alloc.txt) matched, including
50,035 Rust requests for 62,544,845 bytes per 100,000-node layout.
Process peak changes ranged from −3,328 to +204 KiB including setup
and checks. Neither measure establishes live heap or guest headroom.
The largest generated input exceeds the guest HTML limit.

## Guest paint diagnostics

The unmodified [checkpoint fixture](../crates/isolator/src/checkpoint.rs)
was also compared as a **complete** paint, separately from its partial
observations. Build the release guest with `sh tests/build-renderer.sh`
in each revision. Compile the same Linux host with `cost-probe` once per
guest. For example, in each checkout run

```sh
BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm" cargo build --offline --locked \
    -p isolator --features cost-probe --bin isolated-renderer
```

Send the existing v2 RasterRequest and v4 PageRequest from the two
checkpoint tests to `target/debug/isolated-renderer 1 32 32` with
`--raster` and `--page` respectively. Keep the 320 × 240 viewport,
zero offset and mask, no resources and the exact HTML. Compare the
entire stdout between revisions per protocol. Read fuel, linear memory
and exhaustion on stderr. The local comparison used rustc directly
with the same debug Wasmi library on both sides and the existing
`embedded` and `cost-probe` features. The second run repeated all counts.

| Request | Baseline fuel | Candidate fuel | Equal bytes |
| --- | --- | --- | --- |
| v2 | 6,533,489 | 6,430,942 | 307,266 |
| v4 | 6,534,373 | 6,431,826 | 307,266 |

Both modules used
5,373,952 linear memory bytes with no exhaustion. The 102,547-unit
difference in each full operation exceeds the 80,000-unit diagnostic
radius. It cannot locate the partial fill or attribute the change to
style visits alone. Keep the [failed observations](../docs/progress.md#styled-layout-setup)
separate from reply parity and from native timings.

## Apple Silicon full layout

Compare `67d91f5` with `0946148` using the uninstrumented command
above. The [first](results/apple-flow-a.txt) and [second](results/apple-flow-b.txt)
runs on an M3 Pro with macOS 27.2.1 and low power mode off each
matched 82,945,473 scene and frame bytes. The [20 allocation rows](results/apple-flow-alloc.txt)
matched the Linux observations. These builds isolate the setup change
before the new display roles. Each report starts with six metadata lines.

Values are paired median changes in microseconds with paired MAD
in parentheses, using the 20 pairs after three warm-ups. Negative
values indicate less time. Report both captures to show drift.

| Case | Width | First change (MAD) | Second change (MAD) |
| --- | --- | --- | --- |
| 1,000 nodes | 320 | −1.75 (0.56) | −1.73 (0.60) |
| 10,000 nodes | 320 | −12.73 (8.42) | −1.44 (37.04) |
| 100,000 nodes | 1,024 | −908 (723) | −422 (730) |
| 100,000 nodes | 320 | −401 (458) | −575 (349) |
| Mixed text | 2,048 | −3.33 (5.46) | +28.96 (4.04) |
| Mixed text | 320 | +1.19 (5.79) | +29.27 (8.83) |

Both narrow 1,000-node runs saved more than their paired MAD. The
larger controls had more dispersion, and mixed text slowed in the
second run. The data support a small gain on one ordinary page size.
They do not establish an improvement across workloads.
