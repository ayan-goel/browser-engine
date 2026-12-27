# 271 · Responsive box limits

**Offline fixtures · 2026-12-26 · M6 · X1, R05–R06, R08–R09, S03, V01–V04**

Apply the [comparison grammar](270-size-comparisons.md) to the four
[box limits](230-box-limits.md), including their
[logical names](268-logical-sizing.md). Keep each limit independent of
the declared size. A maximum on an image with automatic dimensions
can scale both axes while keeping the original ratio. Turning that
limit into a declared width could enlarge a small image.

## Decision

Share the numeric part of the axis parser after checking the property's
own keyword. This keeps auto exclusive to minima and none exclusive to
maxima. Store shared sums and comparison lists in the temporary cascade.
Resolve fixed terms using the declaring font, then retain percentage
dependence through inheritance, even if the percentage adds up to zero.
The existing optional limits hold the four computed lengths.

A limit requiring a basis cannot supply a container query width until
the basis is known. A percentage-dependent maximum on a replaced box
also permits it to shrink during intrinsic measurement. Reapply the limit
at placement. Keep the minimum when two resolved limits conflict.

## Scope

Retain the argument, variable, layout and worker limits. No additional
layout pass or extension field. The same restrictions on percentage
arguments and nesting apply as for declared dimensions. Existing table
and indefinite-height limitations remain. No new wire data or privilege.

See [measurements](../progress.md#responsive-box-limits) and
[verification](../verification/rendering.md#responsive-box-limits).
