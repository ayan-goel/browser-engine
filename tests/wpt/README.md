# Offline CSS vectors

Upstream [web-platform-tests/wpt at b8217f317aaa5186cfff734334c4620f574481ce](https://github.com/web-platform-tests/wpt/tree/b8217f317aaa5186cfff734334c4620f574481ce)
supplies five unmodified HTML files from [css/css-color/parsing](https://github.com/web-platform-tests/wpt/tree/b8217f317aaa5186cfff734334c4620f574481ce/css/css-color/parsing)
plus eight from [css/css-box/parsing](https://github.com/web-platform-tests/wpt/tree/b8217f317aaa5186cfff734334c4620f574481ce/css/css-box/parsing)
plus three from [css/css-inline/parsing](https://github.com/web-platform-tests/wpt/tree/b8217f317aaa5186cfff734334c4620f574481ce/css/css-inline/parsing)
plus three from [css/css-display/parsing](https://github.com/web-platform-tests/wpt/tree/b8217f317aaa5186cfff734334c4620f574481ce/css/css-display/parsing)
and four from [css/css-text/parsing](https://github.com/web-platform-tests/wpt/tree/b8217f317aaa5186cfff734334c4620f574481ce/css/css-text/parsing).
The [BSD 3-Clause license](LICENSE.md) comes from the repository root.
The files retain upstream authorship. The [checksums](SHA256SUMS) cover all
24 files. No upstream code runs and none ships in the reader.

## Combined observations

| Selection | Total | Matched | Known failures | Skips |
| --- | --- | --- | --- | --- |
| Color | 142 | 142 | 0 | 0 |
| Margin and padding | 72 | 72 | 0 | 0 |
| Line height | 31 | 31 | 0 | 0 |
| Display | 275 | 273 | 0 | 2 |
| White-space | 72 | 72 | 0 | 0 |
| All | 592 | 590 | 0 | 2 |

These counts combine distinct calls and array rows. Some calls reuse
inputs across validity and computed checks. They describe this sample
only. Invalid display calls preserve both prior values. Invalid white-space inputs
preserve all eight controls.
Only the left and right float groups remain unobserved.

## Color selection

Line numbers are one-based and inclusive. Each selected array row counts once.
Keep every [original observation](../../docs/progress/2026-12-21-acceptance.md#escaped-color-functions).
[ADR 125](../../docs/decisions/125-modern-rgb.md) adds 52 rows.

| Source | Lines | Selected | Matched | Known failures |
| --- | --- | --- | --- | --- |
| [color-computed-hex-color.html](color-computed-hex-color.html) | 25–30 | 6 | 6 | 0 |
| [color-computed-rgb.html](color-computed-rgb.html) | 48–91 | 44 | 44 | 0 |
| [color-computed-rgb.html](color-computed-rgb.html) | 96–111, 113–114, 117–124, 126–133, 135–136 | 36 | 36 | 0 |
| [color-invalid-hex-color.html](color-invalid-hex-color.html) | 17–26 | 10 | 10 | 0 |
| [color-invalid-rgb.html](color-invalid-rgb.html) | 17–20, 22–47 | 30 | 30 | 0 |
| [color-valid-rgb.html](color-valid-rgb.html) | 34–45, 48–49, 53–54 | 16 | 16 | 0 |
| Total | | 142 | 142 | 0 |

Use every hex and invalid RGB row. Of 96 computed RGB array rows,
take all 80 from the first complete literal to the end. Require exact
[calculated colors](../../docs/decisions/146-rgb-calc.md) for nonfinite
math on lines 96–111 and the final 18 font-relative calculations in
comma, space and mixed-unit forms. For [variables](../../docs/decisions/154-variable-color.md)
on lines 113–114 keep the original parent and root declarations.
Check changed root values separately without increasing the denominator.
For validity, take all 16 consecutive complete literal rows, including
12 modern clamping cases, two mixed-unit inputs and two comma controls.
Use the second field as a local RGBA8 reference for these validity rows.

Exclude 19 computed cases and 54 validity rows from the denominator.
Computed lines 31–46 and valid lines 17–32 need missing channels.
Computed line 143 permits alternate serialized precision. Its rounded
value is a separate local control. Computed lines 147 and 149 depend
on scripted changes of container width. Validity lines 58–73, 76–83,
85–92, 94–95 and 97–100 use expressions beyond the literal block.
There are no skips within the 142 rows. This is partial offline evidence.

## Margin and padding selection

Count each call once by its starting line, including shorthand calls with
four named expectations. The [selection](../../crates/engine/tests/wpt/box_cases.rs)
compares all calls in source order with these reviewed lines. No box calls
are excluded.

| Source | Selected lines | Matched / selected |
| --- | --- | --- |
| [margin-computed.html](margin-computed.html) | 28–31, 37, 39, 41, 43 | 8 / 8 |
| [margin-invalid.html](margin-invalid.html) | 15–17, 19–22 | 7 / 7 |
| [margin-shorthand.html](margin-shorthand.html) | 14, 21, 28, 35 | 4 / 4 |
| [margin-valid.html](margin-valid.html) | 15–20, 22–24, 26–31 | 15 / 15 |
| [padding-computed.html](padding-computed.html) | 33–34, 36–39, 41–43, 45–48 | 13 / 13 |
| [padding-invalid.html](padding-invalid.html) | 15–19, 21–23, 25–26 | 10 / 10 |
| [padding-shorthand.html](padding-shorthand.html) | 14, 21, 28, 35 | 4 / 4 |
| [padding-valid.html](padding-valid.html) | 14–16, 18–21, 23–25, 28 | 11 / 11 |
| Total | 72 | 72 / 72 |

The [box runner](../../crates/engine/tests/wpt/boxes.rs) compares all eight
edges before layout for 63 calls. Two-argument positive calls use the input
as the reference. Shorthand calls supply explicit longhands in top, right,
bottom, left order. For valid additions use the initial 16 px font and
the [half-em ex fallback](../../docs/decisions/085-calculated-edges.md).
Line 28 of padding-valid supplies the reference in reverse term order.
Compare its computed components without testing CSSOM serialization.

For nine computed calls with explicit pixel references, use the third
argument as the expectation. Reproduce the 200 px containing width and
40 px font in normal flow. A block with auto width exposes both margins.
Measure all eight edges from its background, a child filling its content
and the next sibling. Start the tested property at 11 px to distinguish
clamping to zero from a dropped declaration. This omits upstream absolute
positioning, transforms and the zero-width parent.

Invalid inputs must preserve margins of 51–54 px and padding of 61–64 px
in that order. A following 73 px width must survive every call in a separate
style observation. The [CSS unit test](../../crates/engine/src/css/box_tests.rs)
requires zero parsed declarations for each invalid input and one for each
positive input.

## Line height selection

The [selection](../../crates/engine/tests/wpt/line_cases.rs) covers every call
in the three line-height files. Count each call once across the declaration
and computed style checks, including repeated inputs from different files.

| Source | Lines | Selected | Matched | Known failures | Skipped |
| --- | --- | --- | --- | --- | --- |
| [line-height-computed.html](line-height-computed.html) | 24, 26–34, 36–37, 39–41 | 15 | 15 | 0 | 0 |
| [line-height-invalid.html](line-height-invalid.html) | 14, 16–18, 20–23 | 8 | 8 | 0 | 0 |
| [line-height-valid.html](line-height-valid.html) | 14, 16–22 | 8 | 8 | 0 | 0 |
| Total | | 31 | 31 | 0 | 0 |

The [unit test](../../crates/engine/src/css/typography_tests.rs) checks
each declaration before the cascade. The [runner](../../crates/engine/tests/wpt/line_height.rs)
inserts a target declaration in a fresh copy of the computed fixture.
Keep its inline-size container, 100 px content width and 40 px inherited
font. Script elements remain inert.
For computed calls, take the third argument or the input itself and compare
the keyword or exact pixels. For validity calls, check the local conversion
at 40 px. Require invalid calls to preserve 17 px and all calls to preserve
a following 73 px width.

- Computed line 24 must return [the keyword](../../docs/decisions/180-line-normal.md)
  `normal` over the prior 17 px value. In two controls set the
  parent's line height to 1.2. Verify the target's prior 1.2 factor
  and 48 px length respectively, then require the keyword over each.
  All four control readings use 48 px. Valid line 14 checks acceptance
  and the local 48 px result.
- [Flat sums](../../docs/decisions/110-line-calc.md) on computed lines 34,
  36 and 37 match 90, 0 and 30 px respectively. Valid line 22 is accepted
  and matches the local 90 px reference.
- Computed lines 39–41 match 200, 2 and 5 px. The [container calculation](../../docs/decisions/115-line-sign.md)
  gives `sign(2cqw - 10px)` a value of −1. The three results distinguish
  a number, a percentage and a length.

[ADR 108](../../docs/decisions/108-line-height.md) requires review on any
change to those results. Across the color, box and line-height selections, all 245 calls
or array rows match.

## Display selection

Count all 275 top-level test calls in these files. The [selection](../../crates/engine/tests/wpt/display_cases.rs)
checks the 108 positive inputs and references in each file against the
other file in source order. Keep each call in its own file's denominator.
Two prior styles and a declaration check still count as one observation.

| Source | Lines | Selected | Matched | Known failures | Skipped |
| --- | --- | --- | --- | --- | --- |
| [display-valid.html](display-valid.html) | 19–20, 23–37, 40–41, 43, 46–51, 53–56, 58–83, 85–110, 112–137 | 108 | 108 | 0 | 0 |
| [display-computed.html](display-computed.html) | 22–23, 26–40, 43–44, 46, 48–53, 55–58, 60–85, 87–112, 114–139, 187–190 | 112 | 110 | 0 | 2 |
| [display-invalid.html](display-invalid.html) | 17–71 | 55 | 55 | 0 | 0 |
| Total | | 275 | 273 | 0 | 2 |

The [parser check](../../crates/engine/src/css/display_tests.rs) requires
one declaration for each matched positive call below. The [runner](../../crates/engine/tests/wpt/display.rs)
compares the computed display keyword to the third argument when present,
otherwise to the input. For valid calls this is a local control in addition
to checking acceptance.

| Valid lines | Computed lines | Inputs in order | Computed keyword |
| --- | --- | --- | --- |
| 19, 64–65 | 22, 66–67 | `grid`, `grid block`, `block grid` | `grid` |
| 20, 91–92 | 23, 93–94 | `inline-grid`, `grid inline`, `inline grid` | `inline-grid` |
| 118–119 | 120–121 | `grid run-in`, `run-in grid` | `run-in grid` |
| 23, 85–86 | 26, 87–88 | `inline`, `inline flow`, `flow inline` | `inline` |
| 24, 47, 58–59 | 27, 49, 60–61 | `block`, `flow`, `block flow`, `flow block` | `block` |
| 25, 53–54, 70–71 | 28, 55–56, 72–73 | `list-item`, `flow list-item`, `list-item flow`, `block list-item`, `list-item block` | `list-item` |
| 72–77 | 74–79 | `flow block list-item`, `block flow list-item`, `flow list-item block`, `block list-item flow`, `list-item block flow`, `list-item flow block` | `list-item` |
| 48, 60–61 | 50, 62–63 | `flow-root`, `flow-root block`, `block flow-root` | `flow-root` |
| 55–56 | 57–58 | `flow-root list-item`, `list-item flow-root` | `flow-root list-item` |
| 78–83 | 80–85 | `flow-root block list-item`, `block flow-root list-item`, `flow-root list-item block`, `block list-item flow-root`, `list-item block flow-root`, `list-item flow-root block` | `flow-root list-item` |
| 26, 87–88 | 29, 89–90 | `inline-block`, `flow-root inline`, `inline flow-root` | `inline-block` |
| 105–110 | 107–112 | All six orders of `inline`, `flow-root`, `list-item` | `inline flow-root list-item` |
| 114–115 | 116–117 | `flow-root run-in`, `run-in flow-root` | `run-in flow-root` |
| 132–137 | 134–139 | All six orders of `run-in`, `flow-root`, `list-item` | `run-in flow-root list-item` |
| 97–98 | 99–100 | `inline list-item`, `list-item inline` | `inline list-item` |
| 99–104 | 101–106 | `flow inline list-item`, `inline flow list-item`, `flow list-item inline`, `inline list-item flow`, `list-item inline flow`, `list-item flow inline` | `inline list-item` |
| 27, 66–67 | 30, 68–69 | `table`, `table block`, `block table` | `table` |
| 28, 93–94 | 31, 95–96 | `inline-table`, `table inline`, `inline table` | `inline-table` |
| 33–34, 36 | 36–37, 39 | `table-column-group`, `table-column`, `table-caption` | Same as input |
| 120–121 | 122–123 | `table run-in`, `run-in table` | `run-in table` |
| 29–32, 35 | 32–35, 38 | `table-row-group`, `table-header-group`, `table-footer-group`, `table-row`, `table-cell` | Same as input |
| 37 | 40 | `none` | `none` |
| 40, 62–63 | 43, 64–65 | `flex`, `flex block`, `block flex` | `flex` |
| 41, 89–90 | 44, 91–92 | `inline-flex`, `flex inline`, `inline flex` | `inline-flex` |
| 116–117 | 118–119 | `flex run-in`, `run-in flex` | `run-in flex` |
| 43 | 46 | `contents` | `contents` |
| 49, 95–96 | 51, 97–98 | `ruby`, `inline ruby`, `ruby inline` | `ruby` |
| 50 | 52 | `ruby-base` | `ruby-base` |
| 51 | 53 | `ruby-text` | `ruby-text` |
| 68–69 | 70–71 | `block ruby`, `ruby block` | `block ruby` |
| 122–123 | 124–125 | `run-in ruby`, `ruby run-in` | `run-in ruby` |
| 46, 112–113 | 48, 114–115 | `run-in`, `run-in flow`, `flow run-in` | `run-in` |
| 124–125 | 126–127 | `run-in list-item`, `list-item run-in` | `run-in list-item` |
| 126–131 | 128–133 | `flow run-in list-item`, `run-in flow list-item`, `flow list-item run-in`, `run-in list-item flow`, `list-item run-in flow`, `list-item flow run-in` | `run-in list-item` |

The [flow aliases](../../docs/decisions/118-display-flow.md) account for ten
matches across the two files. [Contents](../../docs/decisions/137-display-contents.md)
accounts for two separate keyword matches on a div. [Block flow list items](../../docs/decisions/145-list-flow.md)
account for 22 matches. [Block flow roots](../../docs/decisions/155-flow-root.md)
add 22 matches including 16 with markers. [Run-in flow](../../docs/decisions/166-run-in.md)
adds six plain and 16 marked matches. [Inline flow list items](../../docs/decisions/164-inline-list.md)
add 16 matches. [Block tables](../../docs/decisions/172-table-flow.md)
add 16 matches. [Table wrappers and tracks](../../docs/decisions/178-table-roles.md)
add 16 matches for inline and run-in tables, columns, groups and
captions. [Horizontal ruby](../../docs/decisions/174-ruby-flow.md)
adds 18 matches. [Atomic flow roots](../../docs/decisions/171-atomic-flow.md)
add 34 matches including 24 marked calls. [Implicit grids](../../docs/decisions/177-grid-flow.md)
add 16 matches. [Single-line flex](../../docs/decisions/176-flex-flow.md)
adds 16 matches.
Require zero declarations and exact preservation of both prior styles
(`none` and `inline` in separate documents) for each invalid call.
A following 73 px width must survive every literal input.

Computed lines 187 and 188 each count once. For [absolute and fixed](../../docs/decisions/182-position-flow.md),
change inline style on one parsed target per group and recompute after
each assignment. Require inline-table to compute to table. Require
inline, all eight internal table roles, ruby-base, ruby-text and
inline-block to compute to block. Require inline-flex and inline-grid
to keep their inner modes as flex and grid. Preserve list-item and
contents. Clear position and display in order, verify the original
style and check that inline works again. These 17 comparisons per
group and the extra controls add no callers. Keep both whole float
groups on lines 189–190 skipped under [ADR 116](../../docs/decisions/116-display-vectors.md).
No script or CSSOM setters run.

## White-space selection

The [selection](../../crates/engine/tests/wpt/white_space_cases.rs) includes
every top-level call in the four files that test `white-space` directly.
Count one call per line, including each invocation of
`test_valid_and_computed_value`. Its body on shorthand lines 11–12
defines the checks and supplies no additional inputs.

| Source | Lines | Selected | Matched | Known failures | Skipped |
| --- | --- | --- | --- | --- | --- |
| [white-space-valid.html](white-space-valid.html) | 14–19 | 6 | 6 | 0 | 0 |
| [white-space-computed.html](white-space-computed.html) | 15–20 | 6 | 6 | 0 | 0 |
| [white-space-invalid.html](white-space-invalid.html) | 14–19 | 6 | 6 | 0 | 0 |
| [white-space-shorthand.html](white-space-shorthand.html) | 15–18, 20–21, 23–25, 27–29, 31–33, 35–37, 40–41, 44–48, 51–53, 55–57, 59–60, 62–63, 65–67, 70–71, 74–80, 83–87, 90–91 | 54 | 54 | 0 | 0 |
| Total | | 72 | 72 | 0 | 0 |

The [declaration test](../../crates/engine/src/css/typography_tests.rs)
requires one declaration for `normal`, `pre`, `nowrap`, `pre-wrap`, `break-spaces`
and `pre-line` on valid lines 14–19 and computed lines 15–20.
The [style test](../../crates/engine/tests/wpt/white_space.rs)
compares mode and trim in eight fresh documents. Start with the six
modes above, `preserve-breaks nowrap` and
`preserve nowrap discard-before discard-after discard-inner`.
The valid file's state check is a local control. Use the input as the
keyword reference in both files and the explicit third argument for
shorthand positives. Require the [six aliases](../../docs/decisions/123-space-flow.md)
on shorthand lines 15–18 and 20–21, the [three nowrap calls](../../docs/decisions/124-nowrap.md)
on lines 23–25, the [three pre-wrap aliases](../../docs/decisions/147-preserve-wrap.md)
on lines 27–29 and the [three pre-line aliases](../../docs/decisions/130-text-breaks.md)
on lines 35–37 to parse once and compute to the reference in every document.

Require the 22 [trim combinations](../../docs/decisions/156-space-trim.md)
on lines 51–53, 55–57, 59–60, 62–63, 65–67, 70–71 and 74–80 to
match their canonical references. The separate scene and pixel replay
covers the same calls without adding observations.

Require the [three break-spaces calls and both orders of preserve-breaks
nowrap](../../docs/decisions/163-space-finish.md) on shorthand lines
31–33 and 40–41 to parse once and match each reference. Require zero
declarations and all eight prior values intact for all six invalid file
calls and shorthand lines 44–48, 83–87 and 90–91. In all 72 cases, a
following 73 px width must apply.

[ADR 122](../../docs/decisions/122-white-space-vectors.md) explains the
selection. The separate `white-space-shorthand-longhands.html` and
`white-space-shorthand-text-wrap.html` files test other properties.
They are outside the denominator, as are the individual longhand suites.

## Reproduction

From the repository root with the locked dependencies cached, run

```sh
shasum -a 256 -c tests/wpt/SHA256SUMS &&
cargo test --offline --locked -p engine --test wpt -- --nocapture &&
cargo test --offline --locked -p engine --release --test wpt -- --nocapture &&
cargo test --offline --locked -p engine --lib css:: &&
cargo test --offline --locked -p engine --release --lib css::
```

The [color selection](../../crates/engine/tests/wpt/corpus.rs) reads literal fields
at build-fixed paths. The [runner](../../crates/engine/tests/wpt.rs) constructs
two fresh documents for each row. It compares the engine's computed
color with the reference channels, rounding fractional alpha to the nearest
byte. The [declaration check](../../crates/engine/src/css/color_tests.rs)
requires one declaration for each of 102 accepted positives. The 40
invalid rows must parse zero declarations and preserve
both inherited red and a prior `color:#123456` in separate documents.
Check a following 73 px width for every row in both documents. Any
change in a known result, including a new match, fails the run.
This adapts WPT inputs to a computed style observation. It does not test
CSSOM setters, serialization, support queries, browser harness behavior or
the upstream fuzzy comparator.

Lines 49 and 50 of `color-computed-rgb.html` reproduce the two original escape gaps.
After decoding the source string escapes, the CSS values are
`r\gb(00, 51, 102)` and `r\67 b(00, 51, 102)`. Both must compute to
`#003366ff`. The [initial run](../../docs/progress/2026-12-21-acceptance.md#offline-css-color-vectors)
inherited red on both rows. All 90 original color rows still require an exact match.
The regression compares both escaped names directly with the literal spelling.

To refresh, retrieve the same paths and root license at a reviewed full
Git commit via GitHub's contents API. Match the downloaded bytes to the
upstream blob IDs, review the license, selection and expected results, then
regenerate the checksum list in its current order and record both builds.
Keep fetching separate from the offline run.
