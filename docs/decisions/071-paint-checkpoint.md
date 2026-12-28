# 071 · Stop a disposable worker during fixture paint

**Test only · 2026-12-22 · M4 · A03, B13, R08–R09, S03**

Extend [ADR 049](049-launch-study.md) after both the
[page readings](069-page-resources.md) and the oversize refusal. Keep
the earlier pre-input stop. Sending a packet or delaying a signal cannot
distinguish startup from painting or a completed reply. A guest callback
would break the [zero-import boundary](039-wasmi.md).

## Observe the ordinary renderer

Only the study wrapper enables the [paint checkpoint](../../crates/isolator/src/checkpoint.rs).
For operation 32 on tab 1 it checks the fixed dimensions and markup and
uses the ordinary import-free module with independent v2 IDs. Wasmi pauses
the same invocation twice on fuel exhaustion. The original calibration used 3.7 million
units including setup, then at most 600,000 more. The
[page optimizations](094-page-packets.md#renderer-capacity) moved
the first pause to 5,654,000 because face setup takes longer and opaque
rows copy in one step. At `ae8c64b` that stopped before the first row.
At `a3dbcb9`, 5,694,000 then 5,000 gave Linux and Apple Silicon
15,680 then 48,320 pixels on the same unfinished surface. The next
whitespace and color changes shifted that interval again. Revision
0.74 used 5,679,000 then 5,000. With [pre-line](130-text-breaks.md)
revision 0.75 used 5,698,000 then 5,000. Both hosts paused at 9,600 then 42,240
pixels. Both stops must fall inside the body fill.
Together they use less than the ordinary 500 million ceiling. A trap,
early finish or changed paint phase fails.

The color, list and space changes at `15882cb` moved the first pause
out of the fill. Both hosts failed with `Output`. At 5,750,000 fuel
both diagnostics saw just 295 pixels on the first pause and 30,720
on the next. For revision 0.77 move the first pause another 3,000
units into that fill to leave room on both sides. Keep the 5,000-unit
second slice, pixel thresholds, white suffix and mandatory single
attempt unchanged. See [the paired checks](../progress.md#combined-css-and-trust-checks).

At `0fd6c6e`, both the original and the [v4 study](151-raster-owner.md)
stopped outside the required fill. The v2 diagnostic found the first
partial pair at 5,821,000 then 5,000. Move three thousand units further
into the fill to avoid its leading edge. For v4 allow another five
thousand units of setup for the larger packet and page operation.
Revision 0.79 therefore starts at 5,824,000 for v2 and 5,829,000 for
v4. Keep the second slice and all acceptance checks unchanged. See
[the combined evidence](../progress.md#combined-controls-and-paint).

At `4373216` the integrated layout moved the body fill past both
fixed pauses. The v2 diagnostic found 113 then 15,680 pixels starting
at 5,896,000. Start one 5,000-unit slice further into that fill,
preserving the existing 5,000-unit setup difference for the v4 request.
Revision 0.80 uses 5,901,000 for v2 and 5,906,000 for v4. Keep the
same second slice, pixel checks, rejection controls and guest limit.
See [the integration results](../progress.md#integrated-line-layout).

At `cb13957` the integrated display modes shifted setup beyond the
previous diagnostic range. Both hosts rejected both old observations.
An offline Linux control centered 100,000 units later still failed.
Its separate mode 2 and 8 diagnostics located growing fills at
6,073,000 (23 to 7,680 pixels) and 6,078,000 (25 to 8,000). Those
first counts are close to the required minimum. Move both observations
7,000 units further into the fill, to 6,080,000 and 6,085,000. Keep
the 5,000-unit second slice and every surface check. See the
[integrated results](../progress.md#integrated-display-contexts).

On the combined display guest the old positions returned Output.
The Linux v2 diagnostic at 6,052,000 measured 33,920 and 67,200
pixels. The independent v4 diagnostic at 6,057,000 measured 34,240
and 67,520. Both end close to the 76,800-pixel boundary. Move
each first observation 2,000 units earlier to leave more room for
the unchanged second slice. At 6,050,000 and 6,055,000 both
hosts matched in debug and release. The observed counts were
20,480 and 53,760 for v2 and 20,800 and 54,080 for v4. Keep these
observations exclusive to the paint study.

At `19b5be5` both hosts rejected both prior observations. The
diagnostic found 40,000 and 72,640 filled pixels at 5,978,000 fuel
on v2, then 40,320 and 72,960 at 5,983,000 on v4. The later samples
leave fewer than 4,200 of 76,800 pixels white. Move each observation
3,000 units earlier, to 5,975,000 and 5,980,000, keeping the same
second slice, fixture and complete suffix checks.

After [scene storage](185-scene-storage.md) at `7e63eac`, both
hosts rejected both prior pauses. V2 at 5,971,000 yielded 38,400
and 71,040 pixels. V4 at 5,976,000 yielded 34,560 and 67,200 pixels.
To leave more unfinished rows, move each first observation 3,000
units earlier to 5,968,000 and 5,973,000. Keep the second slice,
full pixel tests, signed protocol and ordinary budgets unchanged.

At `d4e4da3` Linux and Apple Silicon rejected both earlier positions.
V2 reported Output and the diagnostic found 45 then 9,600 pixels at
5,984,000 fuel. V4 reported Trap and found 305 then 31,680 pixels at
5,993,000. Sample inside the region of complete rows instead of the
first small portion of the fill. Use 5,991,000 and 5,996,000 with the
same 5,000-unit second slice and complete prefix and suffix checks.
Keep the runtime budget unchanged.

At `d241d6a` both Linux and Apple Silicon reported Output at both
previous positions. V2 found 175 then 20,480 pixels starting at
6,007,000 fuel. V4 found 127 then 16,320 starting at 6,012,000.
Use the second sample from each diagnostic as the new first observation.
These positions, 6,012,000 and 6,017,000, already show complete rows
and leave room for another 5,000 units on each unfinished surface.
Retain the fixed single attempt, every pixel check and all runtime limits.

Both hosts reported Output at both previous positions on `03f947f`.
V2 found 243 then 26,240 pixels at 6,016,000 fuel. V4 found 195
then 22,080 at 6,021,000. Each second reading contains complete
rows and leaves over 50,000 white pixels. Start there at 6,021,000
for v2 and 6,026,000 for v4. Check growth in the original 5,000-unit
second slice. No change to retries, pixel checks or runtime limits.

At `a875c5d` both previous pauses returned Output on Linux and
Apple Silicon. The v2 diagnostic saw 296 then 30,720 pixels starting
at 6,093,000 fuel. V4 saw 245 then 26,560 at 6,098,000. Move 4,000
units into each measured interval to leave the first partial row
behind and keep headroom for the second sample. Use 6,097,000 and
6,102,000. Keep the 5,000-unit slice and all acceptance checks.

At `5586e47` both hosts reported Output for each old observation.
Neither diagnostic found a pair within 80,000 fuel. An offline Linux
study tried resuming from before heap growth but exhausted fuel during
growth. Instead, a disposable host used fresh calls to observe on
the same guest and packets. From each prior position it tested offsets
of 84,000 and up in 4,000-unit steps in both directions. V2 first
showed 191 then 21,760 pixels at 6,333,000 and v4 showed 284 then
29,760 at 6,334,000. Both first samples were still on row one.

Independent 1,000-unit steps near each result found a shared interior
point at 6,338,000. V2 counted 21,760 then 54,400 and v4 counted
23,360 then 56,000. Keep separate constants because future parsing
changes can affect just one protocol. The second slice, diagnostic
range, signed single attempt, pixel checks and guest limits stay fixed.
See [the combined results](../progress.md#visual-and-dom-verification).

At `e2a357f` both hosts rejected both 6,338,000-unit pauses with
Output. The independent diagnostics found growing fills at 6,302,000
fuel. V2 showed 29,120 then 61,760 pixels and v4 showed 30,720 then
63,360. Move each first pause 1,000 units earlier to leave more
white rows after the second pause. Keep the second slice, mandatory
single attempt, diagnostic range and pixel checks unchanged.
See [the reader and image results](../progress.md#reader-and-image-verification).

The [box, text and table batch](../progress.md#box-text-table-and-trust-evidence)
moved both fills past the 80,000-unit diagnostic range. An uncommitted
2,000-unit scan of the combined guest from 6 to 9 million fuel found one
growing window in each protocol, 6,422,000 through 6,430,000. Pause at its
midpoint, 6,427,000. The second slice, single attempt, diagnostic range
and pixel checks are unchanged.

The [flex and Field Notes batch](../progress.md#flex-field-notes-and-one-page-evidence)
made the fixture cheaper and moved both fills down past the same range. A
4,000-unit scan from 6 to 7 million found one window in each protocol,
6,320,000 through 6,328,000. Pause at 6,325,000 with the same checks.

The [grid and content batch](../progress.md#grid-content-and-effects) moved
both windows to 6,596,000 through 6,604,000 units in the same kind of
scan. Pause at 6,601,000 with the same checks.

The [HTML defaults batch](../progress.md#defaults-trial-app-and-launch-counts)
moved the shared window to 6,656,000 through 6,664,000 units. Pause at
6,661,000 with the same checks.

The [tree and sharp page batch](../progress.md#html-tree-foreign-content-and-sharp-pages)
separated the two windows. V2 grows from 7,232,000 through 7,236,000 units
and v4 from 7,248,000 through 7,256,000. Pause at 7,236,000 and 7,252,000
with the same checks.

The [lists and inline text](../progress.md#lists-and-inline-text) change moved
v2 to 7,132,000 through 7,136,000 units and v4 to 7,148,000 through 7,156,000.
Pause at 7,136,000 and 7,152,000 with the same checks.
[Joined margins](../progress.md#joined-margins) left both points valid.

[Boxes beside floats](../progress.md#boxes-beside-floats) moved v2 to 7,308,000
through 7,316,000 units and v4 to 7,328,000 through 7,332,000. Pause at
7,312,000 and 7,332,000 with the same checks.

[Table widths](../progress.md#table-widths) moved v2 to 7,116,000 through
7,120,000 units and v4 to 7,132,000 through 7,140,000. Pause at 7,120,000 and
7,136,000 with the same checks.

[Page details](../progress.md#page-details) moved v2 to 7,206,000 through
7,216,000 units and v4 to 7,224,000 through 7,233,000. Pause at 7,211,000 and
7,228,000 with the same checks.

[Form and table paint observations](../progress.md#form-and-table-paint-observations)
at `5f6f8d5` returned Output for both old pauses on Linux and Apple Silicon.
The v2 diagnostic at 7,143,000 showed 42,240 then 74,880 body pixels.
The v4 diagnostic at 7,160,000 showed 41,920 then 74,560. These second
readings leave seven or fewer white rows before the surface is complete.
Move the first pause in each protocol 3,000 units earlier to 7,140,000
and 7,157,000 to allow more room on both sides. Keep the 5,000-unit
second slice, full white suffix, single attempt and runtime limits.

[Automatic spanning cells](../progress.md#automatic-spanning-cells) moved
both first observations before the fill on Linux. The v2 diagnostic at
7,208,000 found 162 then 19,520 pixels. V4 at 7,225,000 found 158 then
19,200. Start at the second observed point in each protocol, 7,213,000
and 7,230,000. Both points are inside the fill with room for the same
5,000-unit second slice. Preserve every surface and lifetime check.

[Image fitting](../progress.md#image-fitting) moved the first samples
outside the fill on Linux. The v2 diagnostic at 7,241,000 yielded 239
then 25,920 pixels and v4 at 7,258,000 yielded 235 then 25,600. Start
at the second observations, 7,246,000 and 7,263,000, to begin at complete
rows and leave room for the original 5,000-unit second slice. Keep the
pixel checks, signed single attempt and ordinary limits unchanged.

[Compact image destinations](../progress.md#compact-image-paint-checks)
moved both pauses outside the growing fill on Linux. The first diagnostic
pairs on the rebuilt guest were 22,400 and 55,040 pixels at 7,242,000
for v2 and 22,080 and 54,720 at 7,259,000 for v4. Both leave over
20,000 pixels on either side of the observation. Use these first pauses
with the same 5,000-unit slice, single attempt and full surface checks.

[Preferred ratios](../progress.md#ratio-paint-observations) moved both
pauses outside the 80,000-unit diagnostic range on Linux. A disposable
host using the same guest, packets and checks found growing pairs from
7,427,000 through 7,436,000 for v2 and 7,444,000 through 7,453,000 for
v4 at 1,000-unit intervals. Maximize the smaller of the colored prefix
and remaining white suffix. Use 7,433,000 for v2 and 7,450,000 for v4.
Preserve the 5,000-unit second slice, signed single attempt and limits.

[Item ordering](../progress.md#item-order-paint-observations) also moved
both positions past the ordinary diagnostic range. On Linux the same
isolated host measured growing pairs at 1,000-unit steps from 7,138,000
through 7,148,000 for v2 and 7,155,000 through 7,165,000 for v4. The
largest smaller margin again selects the interior positions, 7,145,000
and 7,162,000. Keep all surface checks and the 5,000-unit second slice.

[Relative block placement](../progress.md#relative-block-paint-checks)
moved both observations outside the diagnostic range. A separate Linux
host measured growth at 1,000-unit intervals from 7,345,000 through
7,354,000 for v2 and 7,362,000 through 7,371,000 for v4. Maximizing
the smaller colored and white margins separately selects 7,351,000
for v2 and 7,369,000 for v4. Retain the original 5,000-unit second
slice, pixel checks, single attempt and ordinary limits.

[Absolute insets](../progress.md#absolute-inset-paint-checks) moved both
observations out of the fill. V2 at 7,355,000 gave 199 then 22,400
pixels, v4 at 7,373,000 gave 283 then 29,760. The first readings were
still on the first row. Move 5,000 units into the v2 fill and 4,000
into v4 to start on full rows with room before completion. Use
7,360,000 and 7,377,000 with the same second slice and surface checks.

[Relative items](../progress.md#relative-item-paint-checks) put both
fills earlier than the diagnostic window. In a disposable copy, scan
each failed request independently from 84,000 to 600,000 units away
in steps of 4,000, stopping on the first growing pair. Sample every
1,000 units within 12,000 of that point. Maximize the smaller of the
first painted prefix and the last white suffix to leave room on both
sides. V2 at 7,135,000 and v4 at 7,152,000 each left over 19,000
untouched pixels after the same second slice. The signed study still
has one fixed attempt.

[Logical sizing](../progress.md#logical-sizing-paint-checks) moved
both fills beyond the nearby search. Repeating the independent offline
measurements above placed v2 at 7,254,000 and v4 at 7,271,000. Each
pair leaves over 21,000 pixels on both sides of the measurement.
Keep both packets, the second slice and the single signed attempt fixed.

[Calculated dimensions](../progress.md#calculated-dimension-paint-checks)
moved the fill later in each protocol. The same offline scan placed
the v2 pause at 7,449,000 and v4 at 7,466,000, maximizing the smaller
of the painted prefix and remaining white suffix on the sampled grid.
Both retain at least 18,880 white pixels after the second slice.

[Responsive sizes](../progress.md#responsive-size-paint-checks) moved
the fill earlier. The first nearby observations ended at 71,360 pixels
for v2 and 71,040 for v4. Compare neighboring points 1,000 units apart
in a disposable build. Maximizing the smaller of the initial painted
prefix and final untouched suffix gave 7,402,000 and 7,420,000
respectively. Keep the existing second slice and both surface checks.

[Responsive limits](../progress.md#responsive-limit-paint-checks) moved
both fills later than the nearby diagnostic range. The independent
offline scans selected 7,502,000 for v2 and 7,519,000 for v4. On
the 1,000-unit grid these maximize the smaller margin, leaving at
least 21,440 pixels on either side of the measured interval. Both
protocols keep one signed attempt and the original second slice.

[Inline document checks](../progress.md#document-check-paint-observations)
changed the static module build. The first nearby observations began
on the first row at 273 and 269 pixels. Compare 1,000-unit steps
around each pair and maximize the smaller of the first colored prefix
and last white suffix. V2 at 7,518,000 and v4 at 7,535,000 keep
over 21,000 pixels on either side with the original second slice.

After [horizontal scrolling](312-wide-pages.md), the old v4 pause
missed the fill and v2 reached just 312 pixels. Across 1,000-unit
steps from 7,514,000 to 7,525,000, the largest smaller margin between
the two samples and the ends of the fill was 19,200 pixels for v2 and
20,160 for v4. Use 7,521,000 and 7,519,000 respectively. Keep the
second slice, single attempt, full surface checks and production budgets.

Calibrate offline on any change. Revision 0.81 applies the same
diagnostic independently to each protocol. A change to the page packet
parser can move just one fill. Keep the original bytes and entry point
for the failed request, mode 2 for v2 or mode 8 for v4. Never infer a
successful v4 sample from a v2 offset. Only after a failed unit test, try
up to 40 independent observations within 80,000 fuel of the expected
point and report the first growing pair. The test still fails and a
reviewer must verify the new point on both hosts. This trades extra
time on a failure for an actionable diagnostic. The signed worker
never runs this search and its single attempt remains mandatory.

The [painter](../../crates/engine/src/paint/frame.rs) fills the 320 × 240
white surface in row order with opaque #112233 before drawing the link.
Look for 16 consecutive body pixels, count the full painted prefix and
check every remaining byte for white. Require strict growth at the same
offset with at least one pixel left. This adds two memory inspections and
depends on the fixture, interpreter costs and paint order. Recheck those
assumptions if the guest changes. The observation is meaningful only for
this trusted local build. It confers no authority on guest data.

## Stop and replace

Only this child has a private pipe in place of discarded stderr. The
wrapper sends two little-endian pixel counts and holds the unfinished
invocation until killed or its own deadline expires. No guest imports,
client-supplied descriptors, target PIDs or new XPC methods. Keep the
[peer checks](050-launch-identity.md), [signed page requests](062-renderer-requests.md)
and [bounded transfers](067-bounded-pipes.md).

The launcher checks the counts before signalling only its own unreaped
child. Require SIGKILL at wait4, positive CPU and peak RSS within limits,
EOF with no surplus on the progress pipe and zero stdout bytes. Preserve
the five-second operation deadline. Cleanup after a failed proof or
timeout cannot count as cancellation. Require a separate numbered
request to the same launcher for a fresh child and exact frame.

This proves termination with a paint suspended between two portions
of the fill. It does not measure signal latency during uninterrupted
execution, exercise an image decoder, simulate caller loss or test a
user pressing Stop. See the [verification steps](../verification/renderer.md#disposable-renderer-launcher)
and [recorded run](../progress.md#disposable-paint-cancellation).
