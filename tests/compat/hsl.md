# Local HSL theme colors

The [native matrix](../../crates/engine/tests/hsl.rs) has 48 distinct
declaration values. All HTML, CSS and expected colors are original local
examples. Keep these separate from the [pinned controls](../wpt/README.md).
Each value must set the expected foreground and currentcolor background
and leave the following width at 73 px. Count it once even if several
fields differ. The test checks uniqueness and prints selected, passed,
failed and skipped counts. Require 48 passes, zero failures and zero
skips. A duplicate, missing row, crash, timeout or absent summary fails
the run. There is no individual timeout per declaration.

| Group | Cases | Required result |
| --- | ---: | --- |
| Literals | 24 | Exact straight RGBA8 for each hue sector, angle units, wrapping, clamps, alpha and rounding. |
| Custom properties | 8 | Resolve inherited components, comma lists, a complete swatch, missing names and a cycle fallback. |
| Rejections | 16 | Keep #123456ff despite the invalid important declaration. |
| Total | 48 | Compare all three fields with no tolerance. |

## Hand calculation

Count degrees from red toward yellow, green, cyan, blue and magenta at
60° intervals. At full saturation and 50% lightness, the endpoints
of each interval differ in exactly one channel. Interpolate that
channel before rounding. For 210°, 50% saturation and 40% lightness,
the span is 40 percentage points centered on 40%. Halfway between
cyan and blue this gives 20%, 40%, 60%, or bytes 51, 102, 153.
At 15°, 80%, 50%, the range is 10–90% and green is one quarter of
the way up, giving 90%, 30%, 10%. Half-byte ties give 230, 77, 26.
Apply the alpha independently, even at zero.

## Additional checks

The [procedure](../../docs/verification/rendering.md#hsl-theme-colors)
also checks invalid computed values, bounds, cancellation, linked
pixels, [guest masks and depth](../../crates/isolator/tests/hsl.rs).
These controls, build profiles and replays add no rows. For the native
link, red at alpha 128 over blue yields (128, 0, 127, 255). The second
link leaves that row's blue backdrop intact over its entire rectangle,
including its transparent border. Hit testing must still return reset.
