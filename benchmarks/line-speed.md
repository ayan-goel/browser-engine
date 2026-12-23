# Joined line measurement

[ADR 165](../docs/decisions/165-line-speed.md) compares
`59ba4df7883bc7602ec80cc4b1caeb25e179dc68` and the staged engine for
0.80-line-speed.1. The Git trees for `crates/engine/src` identify the
baseline `3c868aae6246d16a364002a2274b0f220ab38977`, the initial
candidate `014468b5989dd5f586cbaec76145118cc38d7014` and the
[demand-initialized callback](#on-demand-initialization)
`e6aebc86dbe8bc04f3112fa2eed9e0566bb48d35`. The same [probe](line-speed.rs)
calls styled normal flow with the original painter closure on the base
and one fresh `line_measure()` callback per layout on the candidate.

## Reproduction

Use a clean checkout of this revision with Rust 1.88.0, cached crates
and Python 3.10 or newer on Linux or Apple Silicon. The [runner](line-speed.sh)
archives both engine revisions under a fresh directory in target. It checks
the fixture hashes, compares inputs, makes two release captures and
compares [allocation requests](line-alloc.sh) separately. Read the first
output line for the directory. Retain inputs.txt, both complete reports
and candidate/alloc.txt. On Apple Silicon set RUSTUP_TOOLCHAIN to
`1.88.0-aarch64-apple-darwin` and run the shell at nice 15.

```sh
export RUSTUP_TOOLCHAIN=1.88.0
sh benchmarks/line-speed.sh 59ba4df 616df28
python3 -B benchmarks/test_paint_work.py
```

The [later study](metrics-speed.md) changes the default base to
`e06f0ca`. Only an explicit `59ba4df` selects the pre-165 closure.

To profile the original build separately on Linux, set dir to the
runner's base directory, then run these commands in the repository root.

```sh
rustc --edition 2024 -D warnings -O -L dependency="$dir/target/release/deps" \
    --extern engine="$dir/target/release/libengine.rlib" benchmarks/line-speed.rs \
    --cfg baseline -C link-arg=-pg -C relocation-model=static -o "$dir/profile"
for item in 'latin 200' 'mixed 120' 'marks 100' 'limit 30'; do
    set -- $item
    (cd "$dir" && yes layout | head -n "$2" | ./profile "$1" > "$1.cycles" &&
        gprof -bp ./profile gmon.out | head -n 16)
done
```

## Work

Each generated paragraph has one link and eight DOM nodes. Latin repeats
an ASCII sentence with kern pairs 400 times. Mixed repeats accented words
and punctuation 400 times. Marks repeats combining, fallback and ASCII
characters 100 times. Limit uses 4,096 one-letter words at 1 px. At
2,048 px the 4,097-scalar candidate fails the run check and leaves two
4,095-scalar runs. The other paragraphs use 16 px. The [six existing
controls](README.md#workload) use 1,024 px instead of 2,048. All ten
also run at 320 px. The 100,000-node control exceeds the guest HTML cap.

[Base gprof samples](results/line-profile-59ba4df.txt) at 100 Hz put
72.16% of Latin and 92.86% of Limit in Font::measure. Mixed spent
68.03% there and 24.39% in glyph lookup. Marks spent 42.22% and
44.45% respectively. These samples include setup, checks and both widths.
They include inlined code and can miss shared library work. Keep timing
and allocation builds free of profiling flags.

The probe checks node, style and link counts and the complete scene
against ordinary measurement outside timing. Each workload header
records nodes, HTML bytes, asset bytes, wide width, then runs, measurement
calls and UTF-8 bytes offered for each width. The line breaker still
presents the same candidates. In [the test counter](../crates/engine/src/paint/line_tests.rs)
at 2,048 px, Limit made 16,381 calls offering 16,789,502 bytes.
One 4,097-byte candidate fails before metric lookup on either build.
Each other byte is one printable ASCII character. The candidate compared
16,768,033 successful prefix bytes and skipped their metric iterations,
leaving **17,372 vs 16,785,405**. This counts character visits in the
advance loops only. Equality, text copies and limit checks still run.

## Initial paired observations

[Run A](results/line-speed-a.txt) and [run B](results/line-speed-b.txt)
ran December 22, 2026 on a shared four-vCPU Xeon Platinum 8559C VM with
Ubuntu 24.04.5, Linux 6.8.0-147-generic x86-64, Rust 1.88.0, binutils
2.42 and Python 3.12.3. One-minute load ranged from 11.95 to 14.10.
Other builds were active and power settings unavailable. Do not project
these times to a quiet desktop.

Before timing each case, compare complete Debug-formatted scenes with
ordered anchors and both focused 480-row RGBA frames at unit scale.
Cancel a replay while visiting items, then recover on the same painter
and check a fresh paint. Each run matched 82,945,473 bytes across ten
cases. Separate retained processes keep the DOM, computed styles, images,
faces and reference scenes. Time wide then narrow layout only, retaining
the first result through the second. Check both scenes after each cycle.
No parsing, style computation, image decode, paint, comparison or final
scene drop in either interval.

The [paired driver](line-speed.py) excludes three warm-ups, alternates
starting slots to balance order over 20 pairs and retains pauses. Report
medians with unscaled median absolute deviation (MAD) to limit outlier
influence. Subtract base from candidate within each pair before summarizing.
The table uses milliseconds for the 2,048 px cases. Both reports include
raw nanoseconds and summaries for every case and width.

| Case | Run | Base (MAD) | Candidate (MAD) | Paired change (MAD) |
| --- | --- | --- | --- | --- |
| Latin | A | 9.768 (4.025) | 4.347 (2.501) | −4.521 (4.088) |
| Latin | B | 9.418 (3.457) | 1.839 (0.293) | −5.154 (3.410) |
| Mixed | A | 74.086 (21.377) | 5.028 (3.030) | −72.057 (24.182) |
| Mixed | B | 64.707 (26.722) | 2.226 (0.270) | −62.689 (26.012) |
| Marks | A | 12.395 (3.904) | 11.705 (3.455) | −0.312 (3.257) |
| Marks | B | 13.440 (5.439) | 14.051 (5.920) | +0.179 (2.463) |
| Limit | A | 41.981 (3.485) | 2.927 (0.210) | −38.916 (4.650) |
| Limit | B | 74.500 (36.890) | 3.402 (0.763) | −71.791 (37.357) |

Wide Latin, Mixed and Limit were faster in both captures. Marks, which
needs full positioning, changed direction. At 320 px Latin increased by
1.966 (5.035) and 0.165 (2.917) ms. Color increased by 2.8 (6.6)
and 7.1 (7.4) µs. These changes were smaller than paired dispersion.
The short single-character trees were noisy, including positive wide
changes for 100,000 nodes. No general speed claim, threshold, tail
percentile, browser input latency or signed worker conclusion.

[Allocation rows](results/line-alloc.txt) list case, width, calls and
requested bytes from the [existing counter](../docs/decisions/119-viewport-alloc.md).
All 20 layout intervals matched across builds. Limit at 2,048 px still
requested 26,605,814 bytes across 20,487 calls. The fixed prefix lives
in the callback, which has a 4,224-byte size check. The count excludes
stack use and allocator rounding. Linux VmHWM includes setup and references,
in KiB. Peak changes for the four paragraphs ranged from −120 to +204 KiB.
On Darwin the driver records /usr/bin/time peak bytes separately. No live
heap or worker headroom estimate.

## Clean runner replay

The completed runner repeated all ten cases from fresh archives on the
same Linux host. [Replay A](results/line-replay-a.txt) and
[replay B](results/line-replay-b.txt) used the same engine trees above,
with one-minute load 10.63–12.24. All workload headers, compared byte
counts and allocation records matched the first study. Median paired
wide changes (MAD) in ms were −9.157 (5.870) and −2.175 (0.523) on Latin,
−27.661 (11.365) and −17.722 (1.931) on Mixed, and −67.834 (32.964) and
−85.007 (32.542) on Limit. Narrow Latin changed by +2.074 (3.048) then
−0.035 (0.218) ms. Across the four captures all wide 100,000-node paired
medians were positive but smaller than their MADs. Treat this as a control
to repeat on the target. Single-letter blocks receive no prefix reuse.

## On-demand initialization

[Guest observations](../docs/progress.md#joined-text-measurement)
prompted a second comparison with the entry initialized on demand.
The first four captures above describe the eager version.

[Final A](results/line-demand-a.txt) and [final B](results/line-demand-b.txt)
on the same VM repeated the runner at one-minute load 5.05–5.81.
Both retained the original workload headers, 82,945,473 matching bytes
and all 20 allocation records. Report 2,048 px medians (MAD) in ms,
using the same within-pair subtraction as above.

| Case | Run | Base (MAD) | Candidate (MAD) | Paired change (MAD) |
| --- | --- | --- | --- | --- |
| Latin | A | 3.844 (0.352) | 1.781 (0.152) | −2.006 (0.639) |
| Latin | B | 3.566 (0.029) | 1.517 (0.021) | −2.037 (0.018) |
| Mixed | A | 17.959 (1.105) | 2.080 (0.141) | −15.761 (0.985) |
| Mixed | B | 33.582 (15.434) | 2.964 (0.850) | −28.292 (12.670) |
| Marks | A | 7.716 (0.625) | 7.779 (1.531) | +0.016 (0.701) |
| Marks | B | 7.676 (0.277) | 7.812 (0.418) | +0.109 (0.412) |
| Limit | A | 53.978 (15.501) | 2.937 (0.795) | −50.284 (15.626) |
| Limit | B | 90.058 (49.553) | 4.952 (2.378) | −87.340 (52.489) |

The same three long-line workloads improved. At 320 px the mixed
paragraph saved 1.777 and 1.897 ms within pairs. Plain Latin rose by
15.3 and 0.4 µs, both less than their paired MADs. Marks rose by 54.2
and 69.6 µs. Short controls warrant target follow-up. In particular,
the 10,000-node narrow median rose 72 and 96 µs (MAD 194 and 54 µs).
Prefix matching offers no benefit on those single-character rows.
Paragraph process peak changes ranged from −36 to +140 KiB.

## Apple Silicon replay

The M3 Pro on macOS 27.2.1 ran the same ten cases against
`59ba4df` and `616df28` under Rust 1.88.0 at nice 15. Each of the
[first](results/apple-line-a.txt) and [second](results/apple-line-b.txt)
captures matched 82,945,473 scene and frame bytes. The control and
candidate [allocation records](results/apple-line-alloc.txt) matched
each other and the Linux rows exactly. The comparison covers the
isolated measurement change, before combining the new display modes.

The table uses milliseconds at 2,048 px. Each capture discards three
warm-ups, alternates the first slot and takes the median of 20
within-pair differences. Subtract within each pair to limit drift.
The median absolute deviation in parentheses measures run-to-run
spread within that capture.

| Input | First change (MAD) | Second change (MAD) |
| --- | --- | --- |
| Latin | −0.692 (0.019) | −0.695 (0.016) |
| Mixed | −5.952 (0.139) | −5.910 (0.112) |
| Combining marks | −0.041 (0.015) | −0.060 (0.016) |
| Scalar limit | −11.960 (0.010) | −12.169 (0.018) |

The 320 px color fixture took 1.10 and 0.75 microseconds longer.
Narrow combining text and the wide 100,000-row control changed
direction between captures. Do not extrapolate these timings to all
pages, tails, the interpreted guest or end-to-end browsing.

On an Apple Silicon checkout of the candidate, run
`nice -n 15 sh benchmarks/line-speed.sh 59ba4df 616df28`. For the
stored recordings, six header lines identify revisions, machine, tool
versions and the runner, probe and fixture hashes. Run
`python3 -B benchmarks/test_paint_work.py` to compare case identities,
bytes, sample order and recomputed summaries on either host.
