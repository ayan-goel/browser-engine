# Interpreted page costs

**2026-12-22 · 0.58-packets.4 on d47c5e7 · M4 · A03, R05–R09, V03, S03**

64 KiB was the largest candidate to finish every measured operation with
headroom. At 128 KiB the first frame matched but both later windows ran
out of fuel. The same cutoff stopped the first frame at 256 and 512 KiB.
The [v4 limit](../docs/contracts/isolation.md#page-packets-v4) now also
applies to the wire 3 broker. Older study protocols still use 16 KiB. This is an offline capacity check.

## Reproduce

Run `sh benchmarks/page-cost.sh` from the repository with Rust 1.88.0,
wasm32-unknown-unknown, locked offline dependencies, Python 3 and two
Cargo jobs. The [runner](page-cost.sh) builds a private temporary copy
with only the v4 HTML ceiling set to 512 KiB. The 1 MiB packet, Wasmi
500 million fuel cutoff, zero imports and 192 MiB guest memory limit
stay in force. No Cargo option can enable larger documents in the app.
The host's study feature reports charged fuel, linear bytes and whether
the call exhausted fuel on stderr. Exhaustion is a lower bound on the
work needed to finish. The ordinary worker emits no such report.

[Generated pages](page_document.py) contain navigation, headings, prose,
lists, links, highlighted code and tables, padded to the exact byte count.
The linked CSS is 22,887 bytes. The sheet scan receives only HTML.
Modes 1, 2 and 3 are sheet scan, image scan and raster. No images are
fetched. The first frame is 1024 × 1800. At 16, 64 and 128 KiB test
a 2048 × 2048 window at row 2048 twice per pass, once replacing every
`value` with the equal-byte `café`. Later windows paint more text than
the opening menu. Larger sizes already fail on the opening window.

Each row measures one cold process, including setup, input, output and
exit. Run the 21 cases forward and then backward, with no discarded runs
or warm-up. OS caches can warm. A [fresh parent](page-cost.py) reads
user plus system time and peak RSS for its sole child. Wall time uses
a monotonic clock. Check success and exact agreement with a separate
[native control](page-reference.rs) after recording costs. A refused or
partial reply never qualifies. Use maxima across repetitions to expose
single violations. Two observations do not establish steady-state speed,
a percentile or noise bounds. This is a limit study, with no speed claim.

## Observations

[Linux](page-cost/linux.csv) was a shared x86-64 Xeon Platinum 8559C VM
on kernel 6.8.0-147-generic. [Apple Silicon](page-cost/apple.csv) was an
M3 Pro on macOS 27.2.1 with an ad hoc signed standalone worker. No
AppKit, XPC, entitlements, public inputs or power setting changes. The
Linux wall and CPU readings varied with VM load. Each platform recorded
34 exact matches and eight fuel stops out of 42. Fuel, linear memory and
outcome agreed on both passes across both hosts. No timeout, unexpected
failure or skip. A clean temporary rebuild on the Mac repeated all 21
fuel, linear memory and outcome results.

The first three fuel columns give millions of units per call, with the
later window showing the larger reading. Process maxima include all
modes and both windows where tested. Stopped calls do not predict the
CPU, time or memory a completed frame would have needed.

| HTML KiB | Sheets | Images | First | Later | Mac CPU / wall s | Mac RSS MiB | Linux CPU / wall s | Linux RSS MiB |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 16 | 11.6 | 42.0 | 159.2 | 245.1 | 0.208 / 0.216 | 94.9 | 1.240 / 1.422 | 91.5 |
| 64 | 45.2 | 84.9 | 273.6 | 381.9 | 0.314 / 0.325 | 96.3 | 1.752 / 2.030 | 93.1 |
| 128 | 88.9 | 140.7 | 436.2 | Fuel stop | 0.404 / 0.430 | 53.0 | 2.278 / 2.511 | 49.8 |
| 256 | 177.8 | 254.4 | Fuel stop | — | 0.367 / 0.370 | 21.6 | 1.605 / 2.409 | 18.3 |
| 512 | 355.7 | 481.8 | Fuel stop | — | 0.350 / 0.353 | 25.1 | 2.407 / 3.196 | 21.8 |

At 64 KiB the largest guest used 73,859,072 linear bytes and left
118,061,362 fuel units. The 3 s CPU, 5 s wall and 256 MiB process ceilings
apply independently. More expensive selectors, fonts, images or layout
can still exhaust the guest at smaller sizes. Count the whole signed
launch and aggregate page resources separately before any public use.

## How the engine work was selected

Single Linux probes used the same 16 KiB generated HTML at 1024 × 1800.
On the d47c5e7 guest, image discovery cost 21,729,314 units without CSS
and 127,369,228 with it. Even a one-row raster without CSS exhausted
fuel. With indexed candidate rules, cached widths and glyph spans,
row copies and paired opacity checks, the full styled frame cost
210,294,198. Adding guest size classes brought it to 175,722,791.
In the private large-input copy, the corresponding 64 KiB frame fell
from 408,112,988 to 316,173,377. Scanning ASCII delimiters in runs
and simplifying the width cache led to the final measurements above.

An ASCII-only shortcut lost its benefit on the accented 64 KiB page and
exhausted fuel at row 2048. Reuse ASCII pairs around non-ASCII glyphs
and leave combining marks to full shaping. The native before/after
control compared 16 complete v4 replies across four offsets for generated
documentation, fractional CSS, mixed text and the color markup with its
sheet. Each matched exactly. This sample does not prove equivalence for
every fractional glyph position or font.
