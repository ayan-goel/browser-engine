# Offline CSS vectors

Upstream [web-platform-tests/wpt at b8217f317aaa5186cfff734334c4620f574481ce](https://github.com/web-platform-tests/wpt/tree/b8217f317aaa5186cfff734334c4620f574481ce)
supplies four unmodified HTML files from [css/css-color/parsing](https://github.com/web-platform-tests/wpt/tree/b8217f317aaa5186cfff734334c4620f574481ce/css/css-color/parsing)
and eight from [css/css-box/parsing](https://github.com/web-platform-tests/wpt/tree/b8217f317aaa5186cfff734334c4620f574481ce/css/css-box/parsing).
The [BSD 3-Clause license](LICENSE.md) comes from the repository root.
The files retain upstream authorship. The [checksums](SHA256SUMS) cover all
13 files. No upstream code runs and none ships in the reader.

## Color selection

Line numbers are one-based and inclusive. Each selected array row counts once.
The last two columns record the [escape fix](../../docs/progress/2026-12-21-acceptance.md#escaped-color-functions).

| Source | Lines | Selected | Matched | Expected failures |
| --- | --- | --- | --- | --- |
| [color-computed-hex-color.html](color-computed-hex-color.html) | 25–30 | 6 | 6 | 0 |
| [color-computed-rgb.html](color-computed-rgb.html) | 48–91 | 44 | 44 | 0 |
| [color-invalid-hex-color.html](color-invalid-hex-color.html) | 17–26 | 10 | 10 | 0 |
| [color-invalid-rgb.html](color-invalid-rgb.html) | 17–20, 22–47 | 30 | 30 | 0 |
| Total | | 90 | 90 | 0 |

Use all hex and invalid RGB rows. For computed RGB use the contiguous
legacy comma notation block with literal arguments, including escaped names.
The other 52 computed RGB array rows and three standalone calls are outside
the selection. They cover missing components, expressions, variables, alternate
rounding and dynamic units. The color denominator describes only these 90
observations. It cannot estimate browser conformance.

## Margin and padding selection

Count each call once by its starting line, including shorthand calls with
four named expectations. Include all invalid and shorthand calls, all
two-argument computed calls with pixel inputs and all valid calls without
`calc()`. The [selection](../../crates/engine/tests/wpt/box_cases.rs) checks
the selected and excluded lines together against every call in each file.

| Source | Selected lines | Excluded lines | Matched / selected |
| --- | --- | --- | --- |
| [margin-computed.html](margin-computed.html) | 28–29, 37, 39, 41, 43 | 30–31 | 6 / 6 |
| [margin-invalid.html](margin-invalid.html) | 15–17, 19–22 | None | 7 / 7 |
| [margin-shorthand.html](margin-shorthand.html) | 14, 21, 28, 35 | None | 4 / 4 |
| [margin-valid.html](margin-valid.html) | 15–16, 18–20, 26–27, 29–31 | 17, 22–24, 28 | 10 / 10 |
| [padding-computed.html](padding-computed.html) | 33–34, 36–39 | 41–43, 45–48 | 6 / 6 |
| [padding-invalid.html](padding-invalid.html) | 15–19, 21–23, 25–26 | None | 10 / 10 |
| [padding-shorthand.html](padding-shorthand.html) | 14, 21, 28, 35 | None | 4 / 4 |
| [padding-valid.html](padding-valid.html) | 14–15, 18–21, 23–25 | 16, 28 | 9 / 9 |
| Total | 56 | 16 | 56 / 56 |

Of 72 calls, 12 positive cases require unsupported `calc()` and four
computed calls expect percentages resolved against a containing block.
The style pass preserves percentages for layout. Valid percentage inputs
therefore check exact percentage values, including negative margins.
Invalid calls containing calculations still count. Rejection alone cannot
identify which part of the grammar caused it.

The [box runner](../../crates/engine/tests/wpt/boxes.rs) compares all eight
edges before layout. Two-argument calls use the input as the expected value.
Shorthand calls supply explicit longhands in top, right, bottom, left order.
Positive cases start at zero. Invalid inputs must preserve margins of
51–54 px and padding of 61–64 px in that order. A following 73 px width must
survive every call. The [CSS unit test](../../crates/engine/src/css/box_tests.rs)
also checks that each invalid input yields zero parsed declarations and
each positive input yields one. These checks omit the original positioning,
CSSOM and layout contexts.

## Reproduction

From the repository root with the locked dependencies cached, run

```sh
shasum -a 256 -c tests/wpt/SHA256SUMS &&
cargo test --offline --locked -p engine --test wpt -- --nocapture &&
cargo test --offline --locked -p engine --release --test wpt -- --nocapture &&
cargo test --offline --locked -p engine --lib css::
```

The [color selection](../../crates/engine/tests/wpt/corpus.rs) reads literal fields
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
`#003366ff`. The [initial run](../../docs/progress/2026-12-21-acceptance.md#offline-css-color-vectors)
inherited red on both rows. All selected rows now require an exact match.
The regression compares both escaped names directly with the literal spelling.

To refresh, retrieve the same paths and root license at a reviewed full
Git commit via GitHub's contents API. Match the downloaded bytes to the
upstream blob IDs, review the license, selection and expected results, then
regenerate the checksum list in its current order and record both builds.
Keep fetching separate from the offline run.
