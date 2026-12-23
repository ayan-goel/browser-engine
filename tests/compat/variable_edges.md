# Variable box values

Use the [48 original declaration pairs](../../crates/engine/tests/variable_edges.rs)
as one group in the [offline corpus](README.md). Each row must match
both the entire computed link style and the complete laid-out scene
of its literal control. Each control uses the same DOM, inherited
theme and geometry. The target has a 12 px font, the initial root is
16 px and the parent measures 160 by 100 px. The base target supplies
73 by 23 px of content, 4 px padding, 3 px margin and a 4 px red rule.

| Group | Rows | Independent expectations |
| --- | ---: | --- |
| Size | 12 | Fixed and relative values, fallback, order, case, parent scope and importance |
| Edges | 12 | Physical and logical side ordering, auto margins, omitted values and later overrides |
| Math and borders | 12 | Signed and clamped sums, two edge widths, solid and none, border suppression |
| Recovery | 12 | Empty, absent, cyclic, malformed and wrong-type values, token boundaries and whole-pair resets |

Count each input once even when more than one comparison fails. Require
48 unique inputs, zero failures and zero skipped rows. The two malformed
references leave the base declarations alone. The other ten recovery
examples must either reset the affected fields or use a valid fallback.
Do not count limit probes, masks, widths or build variants as extra rows.

## Pixel checks

The [linked theme](../../crates/isolator/tests/variable_edges.rs)
supplies 10 px of content, a 1 px border and a 3 px end inset. The
style element changes these to 18, 2 and 5. The attribute changes the
end inset to 7 and the start margin from 2 to 4. The left padding is
10 percent minus 8 px. Read the right edge as exclusive.

| Blocked sources | Left | Right at 80 px | Right at 160 px | Height |
| --- | ---: | ---: | ---: | ---: |
| Neither | 4 | 33 | 41 | 10 |
| Element | 4 | 23 | 31 | 8 |
| Attribute | 2 | 29 | 37 | 10 |
| Both | 2 | 17 | 25 | 8 |

Every pixel in the black border and red interior belongs to the
link. The white remainder has no target. Compare all native and guest
bytes before the independent checks. A second case contrasts an empty
token list, a cycle with a fallback and a present value of the wrong type.
