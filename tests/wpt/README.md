# Offline CSS Color 4 vectors

Upstream [web-platform-tests/wpt at b8217f317aaa5186cfff734334c4620f574481ce](https://github.com/web-platform-tests/wpt/tree/b8217f317aaa5186cfff734334c4620f574481ce/css/css-color/parsing)
supplies the four unmodified HTML files below from `css/css-color/parsing/`.
The [BSD 3-Clause license](LICENSE.md) comes from the repository root.
The files retain upstream authorship. The [checksums](SHA256SUMS) cover all
five files. No upstream code runs and none ships in the reader.

## Selection

Line numbers are one-based and inclusive. Each selected array row counts once.
The last two columns record the [initial run](../../docs/progress.md#offline-css-color-vectors).

| Source | Lines | Selected | Matched | Expected failures |
| --- | --- | --- | --- | --- |
| [color-computed-hex-color.html](color-computed-hex-color.html) | 25–30 | 6 | 6 | 0 |
| [color-computed-rgb.html](color-computed-rgb.html) | 48–91 | 44 | 42 | 2 |
| [color-invalid-hex-color.html](color-invalid-hex-color.html) | 17–26 | 10 | 10 | 0 |
| [color-invalid-rgb.html](color-invalid-rgb.html) | 17–20, 22–47 | 30 | 30 | 0 |
| Total | | 90 | 88 | 2 |

Use all hex and invalid RGB rows. For computed RGB use the contiguous
legacy comma notation block with literal arguments, including escaped names.
The other 52 computed RGB array rows and three standalone calls are outside
the selection. They cover missing components, expressions, variables, alternate
rounding and dynamic units. The denominator describes only the 90 selected
observations. It cannot estimate browser conformance.

## Reproduction

From the repository root with the locked dependencies cached, run

```sh
shasum -a 256 -c tests/wpt/SHA256SUMS &&
cargo test --offline --locked -p engine --test wpt -- --nocapture
```

The [selection](../../crates/engine/tests/wpt/corpus.rs) reads literal fields
at build-fixed paths. The [runner](../../crates/engine/tests/wpt.rs) constructs
a fresh inline declaration for each row. It compares the engine's computed
color with the reference channels, rounding fractional alpha to the nearest
byte. For invalid rows, the earlier `color:#123456` must survive untouched.
This adapts WPT inputs to a computed style observation. It does not test
CSSOM setters, serialization, support queries, browser harness behavior or
the upstream fuzzy comparator.

Lines 49 and 50 of `color-computed-rgb.html` reproduce the two gaps.
After decoding the source string escapes, the CSS values are
`r\gb(00, 51, 102)` and `r\67 b(00, 51, 102)`. Both must compute to
`#003366ff`. The engine rejects the escaped function names and inherits
`#ff0000ff` from the red parent. Only that outcome on those exact inputs is
an expected failure. A new mismatch, changed failure or unexpected pass
fails the test. Review the baseline and evidence when fixing an escape.

To refresh, retrieve the same paths and root license at a reviewed full
Git commit via GitHub's contents API. Match the downloaded bytes to the
upstream blob IDs, review the license, selection and expected results, then
regenerate the checksum list in its current order and record both builds.
Keep fetching separate from the offline run.
