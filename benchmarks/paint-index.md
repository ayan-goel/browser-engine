# Frame viewport reuse

[ADR 157](../docs/decisions/157-paint-index.md) follows the
[box intersection study](paint-work.md). Compare base
`6b17fe6c9ea629097b3e7848ea93bbed277cd386` with revision
0.79-paint-index.1. The respective Git trees for `crates/engine/src`
are `2c123735cadadb2700a69ddd052e94ba141b8c16` and
`9b01304af40d6311ada9c952d13cfa1df0f7c778`. The candidate archive
came from the staged tree. Both used the same manifest, lock, fonts,
inflate, fixture loader and probes.

## Work in the item loop

On December 22, 2026, the [base profile](results/paint-profile-6b17fe6.txt)
at 100 Hz attributed 3.41 of 4.05 sampled seconds to `Painter::draw`
on 1,500 cycles of the largest workload, including inlined code.
That includes setup, resets, both paints and validation. Shared library
work is incompletely sampled. The profile alone cannot apportion time
to instructions inside the routine.

In the ordinary x86-64 probes, `objdump -Cd` shows viewport conversion
on entry to each base draw, before the explicit clip branch. The candidate
converts dimensions before entering the item loop in `Painter::render`.
Count one rectangle construction per visited item in the base and one per
frame in the candidate. These are source operations derived from the
checked display lists, not processor instruction counts. A temporary
debug counter at rectangle construction independently observed 99,994
then one on an equally long list of distant fills. No counters in timing
binaries.

| Case | Item visits in both builds, scroll / repaint | Base viewport constructions | Candidate viewport constructions |
| --- | --- | --- | --- |
| index | 34 / 55 | 34 / 55 | 1 / 1 |
| guide | 14 / 24 | 14 / 24 | 1 / 1 |
| color | 42 / 58 | 42 / 58 | 1 / 1 |
| 1,000 | 994 / 994 | 994 / 994 | 1 / 1 |
| 10,000 | 9,994 / 9,994 | 9,994 / 9,994 | 1 / 1 |
| 100,000 | 99,994 / 99,994 | 99,994 / 99,994 | 1 / 1 |

These scenes have no explicit clips. The [band probe](paint-bands.rs)
checks 8,192 unsorted translucent fills with 5,461 explicit clips,
then reversed order, changed scroll and scale without clips, 8,192
empty clips, and finally a cleared list. Each nonempty paint keeps
8,194 cancellation checks and goes from 8,192 viewport constructions to
one. The empty list keeps two checks and goes from zero to one. The same
painter renders each full frame, cancels at publication, then recovers
with six out-of-order bands. Each band matched the corresponding rows.
Reversing layers changed 768 channel bytes on both builds. All 61,440
RGBA bytes matched across builds, SHA-256
`e84fd074029941cc3feb6bf79842a733669e82d32aa0d442f17b4539352b4bd6`.
Each complete 32 × 48 paint requested one 6,144-byte buffer.

## Paired observations

[Run A](results/paint-index-a.txt) and [run B](results/paint-index-b.txt)
used a shared four-vCPU Xeon Platinum 8559C VM, Ubuntu 24.04.5, Linux
6.8.0-147-generic x86-64, Rust 1.88.0 and Python 3.12.3. One-minute
load readings ranged from 5.89 to 6.14. Power controls were unavailable.
Both runs matched 76,245,883 bytes across both scenes and the three
frames per case. The largest synthetic input exceeds isolated HTML limits.

Follow the [original pairing protocol](paint-work.md#paired-observations).
Exclude three warm-ups, alternate the starting build over 20 measured
pairs per case and subtract the base within each pair. Keep outliers.
The median limits their influence and unscaled median absolute deviation
(MAD) describes spread. The table gives milliseconds, median (MAD).
Reports include each process peak in KiB, including setup and references.

| 100,000 nodes | Stage | Base | Candidate | Paired change |
| --- | --- | --- | --- | --- |
| A | Scroll | 1.596 (0.207) | 1.440 (0.167) | −0.164 (0.291) |
| A | Repaint | 1.947 (0.117) | 1.837 (0.073) | −0.148 (0.085) |
| B | Scroll | 1.854 (0.432) | 1.617 (0.306) | −0.402 (0.662) |
| B | Repaint | 2.390 (0.155) | 2.207 (0.270) | −0.135 (0.259) |

Both large scroll changes were smaller than their paired MAD. Index
repaint increased in both captures and color scroll changed sign. The
work counts establish less repeated setup. No speed claim, regression
threshold, tail percentile, input latency or target hardware conclusion.

All six [allocation example](../docs/decisions/119-viewport-alloc.md)
outputs matched byte for byte, including three warm-ups and 100 measured
cycles each. Every steady scroll requested one 1,966,080-byte buffer
and every steady repaint one 614,400-byte buffer. These are synchronous
Rust requests, not live heap, leak or signed memory measurements.

## Apple Silicon replay

Two runs on an M3 Pro with macOS 27.2.1 and Rust 1.88.0 compared
`6b17fe6` to `764d619` at nice 15. The raw [first](results/apple-viewport-a.txt)
and [second](results/apple-viewport-b.txt) reports include host load,
child peak bytes and all six cases. Both matched the same scene and RGBA
streams as the Linux fixtures. The comparison uses three warm-ups followed
by 20 alternating pairs. Subtract the baseline within each pair to reduce
order effects. The median and median absolute deviation (MAD) limit the
influence of individual scheduling delays.

| 100,000 case | Median change in µs (MAD), first | Median change in µs (MAD), second |
| --- | --- | --- |
| Scroll | −20.15 (2.31) | −19.44 (0.73) |
| Repaint | −20.04 (0.79) | −18.29 (1.85) |

The largest case improved in both captures. Its peak rose by 16,384 and
65,536 bytes respectively. Index, guide and color differences were smaller
than the corresponding paired MADs. Keep these as observations of the
two named builds. No claim for a combined guest, latency tails or the
browser as a whole. Use the [Apple procedure](paint-work.md) on these
two revisions and the candidate's probe. Run the comparison tests in
the checkout so the original reports are present.

## Reproduction

Use [the previous commands](paint-work.md#reproduction) from this
revision with `rev=6b17fe6` for the base and the same `HEAD` override
for the candidate. Keep profiling separate. In the same shell run

```sh
for side in base candidate; do
    dir=$scratch/$side
    (cd "$dir" && cargo build --release --offline --locked -p engine --example viewport-alloc)
    rustc --edition 2024 -D warnings -O -L dependency="$dir/target/release/deps" \
        --extern engine="$dir/target/release/libengine.rlib" benchmarks/paint-bands.rs -o "$dir/bands"
    "$dir/bands" > "$dir/bands.rgba"
    for name in index guide color 1000 10000 100000; do
        "$dir/target/release/examples/viewport-alloc" "$name" > "$dir/$name.alloc"
    done
done
for file in bands.rgba index.alloc guide.alloc color.alloc 1000.alloc 10000.alloc 100000.alloc; do
    cmp "$scratch/base/$file" "$scratch/candidate/$file"
done
python3 -B benchmarks/test_paint_work.py
```
