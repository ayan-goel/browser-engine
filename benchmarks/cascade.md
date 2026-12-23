# Cascade costs

[ADR 206](../docs/decisions/206-cascade.md) measures fresh style
computation on a parsed document. The baseline is
`51a8ca1b3fb17f5a2f813a2043941830e8a6e6f0`. The candidate tree in
[inputs](results/cascade-inputs.txt) precedes the results and guides.
Compare the two engine source tree IDs when replaying from a commit.

## Baseline

On Linux, use the baseline engine with the candidate probe. Run from
the candidate checkout under Bash with Rust 1.88.0 and cached inputs.
This diagnostic uses gprof separately from both timed builds.

```sh
export RUSTUP_TOOLCHAIN=1.88.0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1 GIT_NO_LAZY_FETCH=1
mkdir -p target
dir=$(mktemp -d "$PWD/target/profile.XXXXXXXX")
git archive 51a8ca1 Cargo.toml Cargo.lock crates tests/fixtures | tar xf - -C "$dir"
(cd "$dir" && nice -n 12 cargo build --offline --locked --release -p engine --lib)
export CASCADE_HTML="$dir/doc" CASCADE_CSS="$dir/css"
python3 -B benchmarks/cascade.py generate
nice -n 12 rustc --edition 2024 -D warnings -O -L dependency="$dir/target/release/deps" \
    --extern engine="$dir/target/release/libengine.rlib" benchmarks/cascade.rs \
    -C link-arg=-pg -C relocation-model=static -o "$dir/profile"
(
    cd "$dir"
    for item in 'index 500' 'guide 900' 'color 400' 'theme 420' '1000 550' 'classes 300'; do
        set -- $item
        echo "# $item"
        yes style | head -n "$2" | taskset -c 2 nice -n 12 ./profile "$1" > "$1.cycles"
        head -1 "$1.cycles"
        gprof -bp ./profile gmon.out | head -n 24
    done
)
```

The [100 Hz profile](results/cascade-profile.txt) includes both widths,
setup and equality checks. Inlining obscures some costs and shared
library allocations are poorly represented. The main CSS resolver
accounted for 27.93% on index and 26.73% on guide. Neither had active
rules. Token scanning accounted for 14.16% on color. Compound matching
accounted for 4.46% on theme and 5.98% on classes. Applying parsed
properties accounted for 2.02% on the simple 1,000-node rows. Keep
declaration application and the two importance passes unchanged.

The [sibling test](../crates/engine/examples/viewport-alloc/structural.rs)
subtracts an empty linked sheet on the identical document. Before the
change each additional matching sibling cost four allocation requests
for 308 bytes. Afterward the extra cost stayed at 52 calls and 7,698
bytes for both eight and 8,192 siblings. This case exercises one
matching class with repeated tokens and overlapping ID and tag rules.
The separate classes workload also exercises a second distinct class.

## Reproduction

Run [the script](cascade.sh) from the checkout supplying the probes
with two trusted, fully available local tree or commit IDs. Use
Python 3.10 or later, Rust 1.88.0, locked offline inputs, and a quiet
machine. Use the same system and power mode for both builds. The
runner checks fixture hashes, manifests, lock, inflate, fonts, fixture
source and allocation counter against both archives. Each side builds
once into its own temporary directory with one Cargo job. The script
removes build files and prints the directory containing the raw reports.

```sh
export RUSTUP_TOOLCHAIN=1.88.0
base=686cc86aa21c53799691d69812ccc0f2712716d7
candidate=$(git rev-parse 'HEAD^{tree}')
nice -n 12 taskset -c 2 sh benchmarks/cascade.sh "$base" "$candidate"
```

On Apple Silicon use the installed native toolchain and Darwin time
without Linux CPU affinity. Both local trees must be present.

```sh
export RUSTUP_TOOLCHAIN=1.88.0-aarch64-apple-darwin
base=686cc86aa21c53799691d69812ccc0f2712716d7
nice -n 12 sh benchmarks/cascade.sh "$base" "$(git rev-parse 'HEAD^{tree}')"
```

After OS and compiler versions, inputs lists both full trees, both
engine source trees, then Git blob IDs for generated HTML, CSS, the
[probe](cascade.rs), [driver](cascade.py), runner, shared
[pairing code](paint-work.py) and [page generator](page_document.py).

## Work and comparison

Use the [six baseline documents](README.md#workload) and two more.
Theme has 65,536 HTML bytes, 22,887 linked CSS bytes and 1,491 elements.
The CSS hides the sidebar at 320 px. Classes has the same 497 rows
as the 1,000-node page with repeated tokens and conflicting selectors.
The 100,000-node case exceeds guest HTML admission and is native only.

Before timing each case, compare both widths byte for byte in separate
processes. Emit sheet names and the width dependency flag, every
computed value in DOM order, picture callback IDs, the scene including
links, and focused 480-row RGBA. Require a cancelled paint followed by
recovery equal to cold paint. Host tests cover blocked resources and
the four guest policies separately.

Time `compute_for_width` with one immutable DOM per process. Each pass
rebuilds sheets, candidates and the complete style map. Exclude HTML
parsing, layout and output comparison. Include destruction of all but
the last map of each batch. Check that last map and dependency flag
against an untimed reference. Workload headers give the batch length
and input sizes. Process peaks include references and allocator state.
Linux reports KiB, Darwin bytes. A separate executable counts synchronous
Rust allocation requests, including the full requested size of resizes.

Each capture starts fresh processes. Alternate the first build across
three warm-up pairs and 20 measured pairs to limit drift. Measure wide
then narrow in each process. Use the median of candidate minus baseline
within pairs and unscaled median absolute deviation (MAD) to limit the
influence of pauses. Keep all samples. No unchanged-build threshold,
p95, first-frame latency, peak heap or worker headroom claim.

## Linux results

On December 23, 2026, Ubuntu 24.04.5, Linux 6.8.0-147-generic x86-64,
shared four-vCPU Xeon Platinum 8559C VM, Rust 1.88.0, Python 3.12.3.
CPU 2, nice 12, one-minute load 3.43–3.64, power settings unavailable.
The machine was shared with other work. [A](results/cascade-a.txt)
and [B](results/cascade-b.txt) retain all intervals in ns per batch.
Below, medians and paired changes ± MAD are µs per pass, rounded.

| Page | Width | A base → new | A paired | B base → new | B paired |
| --- | ---: | ---: | ---: | ---: | ---: |
| index | 1024 | 10.75 → 9.67 | -1.09 ± 0.45 | 12.10 → 11.22 | -0.66 ± 3.47 |
| index | 320 | 10.67 → 9.63 | -0.96 ± 0.44 | 14.89 → 11.55 | -0.73 ± 1.59 |
| guide | 1024 | 5.40 → 5.17 | -0.37 ± 0.34 | 14.62 → 10.70 | -0.71 ± 1.24 |
| guide | 320 | 5.51 → 5.26 | -0.31 ± 0.33 | 10.04 → 9.71 | -0.88 ± 1.23 |
| color | 1024 | 30.53 → 29.23 | -1.70 ± 1.40 | 64.56 → 64.72 | -0.06 ± 4.15 |
| color | 320 | 31.37 → 29.88 | -2.17 ± 1.12 | 63.78 → 60.01 | -3.49 ± 4.33 |
| 1000 | 1024 | 163.53 → 140.80 | -22.43 ± 2.99 | 329.64 → 174.70 | -30.14 ± 20.90 |
| 1000 | 320 | 161.30 → 144.26 | -15.78 ± 3.04 | 272.14 → 218.33 | -35.14 ± 14.82 |
| 10000 | 1024 | 1867.86 → 1713.03 | -166.83 ± 22.26 | 3276.81 → 2889.82 | -369.98 ± 172.53 |
| 10000 | 320 | 1866.21 → 1685.85 | -183.50 ± 44.98 | 3232.92 → 2872.62 | -331.95 ± 128.01 |
| 100000 | 1024 | 25367.87 → 28645.26 | -3295.21 ± 3946.66 | 21069.41 → 19607.25 | -1145.86 ± 2387.84 |
| 100000 | 320 | 27680.70 → 32741.30 | -2500.05 ± 2336.13 | 20430.64 → 18439.50 | -1662.01 ± 1231.31 |
| theme | 1024 | 1354.07 → 1199.11 | -165.98 ± 90.41 | 1309.03 → 1134.34 | -184.55 ± 67.22 |
| theme | 320 | 1315.95 → 1171.91 | -169.47 ± 56.95 | 1281.48 → 1123.36 | -158.10 ± 40.29 |
| classes | 1024 | 307.92 → 274.20 | -32.43 ± 8.33 | 306.85 → 274.81 | -30.42 ± 7.31 |
| classes | 320 | 305.50 → 270.66 | -33.25 ± 10.58 | 303.77 → 270.68 | -30.73 ± 8.68 |

Both captures showed lower paired time on theme and classes. The
[allocation reports](results/cascade-alloc.txt) agreed exactly between
captures. Wide theme dropped from 10,441 to 5,312 calls, saving 326,864
requested bytes. At 100,000 nodes, 100,042 calls fell to 48, saving
7,999,520 requested bytes. Peak RSS there rose by 16 and 20 KiB.
Both independent medians rose in A at that size even though the median
within pairs fell. Long pauses make the timing effect there uncertain.

On index and guide, allocation counts and bytes were identical.
Color dropped from 330 calls for 80,938 bytes to 272 for 76,282.
Wide color in B had a slightly higher candidate median and a paired
change near zero. In B all three ordinary pages had paired changes
smaller than their MAD at both widths. Retain the allocation reduction
without claiming an ordinary-page latency improvement. See the
[verification record](../docs/progress.md#cascade-costs) for guest
and compatibility results.

## Apple Silicon and integrated checks

The [isolated Mac inputs](results/cascade-apple-inputs.txt) use the
same two trees and probes as the Linux comparison. Use `cc07d4c`
to reproduce the measured optimization from a commit. On the M3 Pro,
Darwin 27.2.0 arm64, Rust 1.88.0, Python 3.14.4, both
[capture A](results/cascade-apple-a.txt) and
[capture B](results/cascade-apple-b.txt) had lower paired medians
on all three ordinary pages at both widths. Relative to the baseline
median for each batch, the reductions ranged from 3.47% to 10.27%.
The [allocation rows](results/cascade-apple-alloc.txt) use native
byte counts. Compare bytes within a host.

Repeat with `51a8ca1` and `203aea0` to include the variable and
script changes. The [Mac inputs](results/cascade-integrated-inputs.txt)
and [Linux inputs](results/cascade-linux-inputs.txt) identify identical
trees and fixtures. Each capture compared 180,206,427 bytes for eight
cases at two widths, including styles, resource lookups, scenes,
hits and frames. Both [Mac](results/cascade-integrated-alloc.txt) and
[Linux](results/cascade-linux-alloc.txt) allocation reports matched
their respective isolated studies. Color used 272 calls in place of
330. Index and guide stayed at 14 and 12. All three fit the original
style storage budget.

The table reports median paired change ± unscaled MAD in microseconds
per fresh style pass. Divide the raw batch intervals by 256 for index
and guide and by 64 for color. Each pair uses the same width.
Negative changes favor the combined build.

| Page | CSS px | [Mac A](results/cascade-integrated-a.txt) | [Mac B](results/cascade-integrated-b.txt) | [Linux A](results/cascade-linux-a.txt) | [Linux B](results/cascade-linux-b.txt) |
| --- | ---: | ---: | ---: | ---: | ---: |
| index | 1024 | −0.485 ± 0.015 | −0.385 ± 0.015 | −0.929 ± 0.836 | −1.130 ± 0.164 |
| index | 320 | −0.472 ± 0.021 | −0.391 ± 0.015 | −0.560 ± 0.550 | −1.085 ± 0.255 |
| guide | 1024 | −0.227 ± 0.016 | −0.178 ± 0.014 | −0.316 ± 0.535 | −0.424 ± 0.219 |
| guide | 320 | −0.219 ± 0.017 | −0.178 ± 0.009 | −0.174 ± 0.541 | −0.416 ± 0.251 |
| color | 1024 | −0.801 ± 0.303 | −0.934 ± 0.090 | −0.513 ± 3.254 | −1.501 ± 1.999 |
| color | 320 | −0.749 ± 0.368 | −0.940 ± 0.066 | +0.045 ± 4.235 | −1.671 ± 1.867 |

On the Mac, all twelve ordinary-page changes favored the combined
build by 3.21–6.55%. Linux index and guide also had lower paired
medians. Narrow color rose by 0.13% in Linux A. All four Linux color
changes were smaller than the paired MAD. Keep Linux color timing
inconclusive. The probe measures repeated style computation only.
These observations cannot establish page load time or script latency.

The first Mac wrapper mistook the first fixture checksum line for
the results directory and copied no reports. The retained isolated
run repeated the full comparison with explicit directory selection.
