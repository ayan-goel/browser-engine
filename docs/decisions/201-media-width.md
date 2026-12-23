# 201 · Screen width queries

**Offline fixtures · 2026-12-23 · M6 · X1, R05–R06, R08–R09, F04, S03, V01–V04**

## Decision

Extend the [fixture style pass](009-styles.md) with an explicit CSS
viewport width. A layout box would give the wrong basis for a narrower
article or sidebar. Using computed root font size would introduce a
cycle if the query changed that size. Use the initial 16 px for both
relative units. Keep fractional CSS widths through comparison. A negative
or nonfinite viewport selects the same rules as the widthless pass.

Collect rules from a matching block at its original position and build
the usual selector index once. Do this before matching any elements.
The alternative of keeping query trees on rules would cost storage
and repeated evaluation during matching. The [sheet collector](../../crates/engine/src/css/cascade/sheet.rs)
instead visits matched bodies again during each style pass. A width
change requires a fresh pass whenever the returned flag is true.
Set it on encountering any eligible media block, including unsupported
queries and misses. This permits unnecessary work on a resize but avoids
stale styles when the next width first crosses a breakpoint. No media
state survives in a computed style.

## Grammar and recovery

Recognize adjacent unescaped at-keywords in [sheet syntax](../../crates/engine/src/css/token.rs).
This keeps the group in `@media(width:320px)` separate from the name
while rejecting `@/**/media`. Leave declaration tokenization alone.
Retain balanced strings, comments and nested groups when locating
commas and block boundaries. A missing closing delimiter can consume
the remainder of the sheet as before.

Apply the [R05 subset](../../SPEC.md#rendering) with ASCII case
insensitivity. A choice needs a supported type, a parenthesized
feature or both. A type followed by features needs `and`, as does
each additional feature. Require the entire choice to match. Reject
percentages, overflow, variables, calculations, boolean features,
range operators, negation and unknown types or features. An independent
comma choice can still match. Ignore media rules inside declarations,
and never descend through other at-rules.

The [matcher](../../crates/engine/src/css/cascade/media.rs) allows
four block levels to limit recursion and repeat scans of nested source.
Count all 16 choice slots including empty ones, even after a match.
Eight features per choice allow several paired bounds. Check the
256-byte body limit before secondary tokenization, counting comments
and whitespace. The initial balanced scan still costs work proportional
to source size. The limits do not bound ordinary selector matching
or replace any existing input, memory, fuel or deadline checks.

## Authority and rollback

Only the caller supplies width and approved linked text. Keep HTML
`media`, type, integrity, relationship, disabled and inline policy
checks ahead of sheet collection. No URL resolution, import lookup,
device inspection or preference reads. Revert the width entry point,
sheet handling and associated [controls](../verification/rendering.md#screen-width-queries)
together, returning callers to the widthless pass, then rebuild the
guest. No stored data, permission or gate change.
