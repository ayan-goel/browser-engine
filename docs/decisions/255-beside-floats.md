# 255 · Boxes beside floats

**Offline fixtures · 2026-12-26 · M4, M6 · R05–R06, R08–R09, X1, N03, S03, V01–V04**

## Problem

A sidebar or picture that floats left often stands beside a box with
`overflow: hidden`, a table or a flexible row. We moved every such box below the
float. `clear: left` and `clear: right` were ignored, as was any `clear` on a float
or a line break. A page that named more than 64 pictures was refused whole.

## Beside a float

[CSS 2.2 section 9.5](https://www.w3.org/TR/CSS22/visuren.html#floats) lets such a
box stand next to floats if it fits and must keep it from overlapping them. An
[opened box](../../crates/engine/src/styled/floats/beside.rs) looks for the first
place where its declared or smallest width fits. Without a declared width it
fills the room. Automatic margins share only what the floats leave.

The outer floats wait until the box closes, so its own text and floats never see
them. Its height is unknown when it opens. It therefore keeps clear of every
float further down as well, which can make it narrower than in Chrome beside
floats of different widths. Laying it out twice would close that gap.

## Clearing

Floats keep the lowest end of each side. Blocks, floats and line breaks may clear
one side or both, and `<br clear>` works as before CSS. Text runs left to right
here, so the logical sides are fixed.

## More than 64 pictures

A page may ask for 64 files. The scan now lists its first pictures in document
order and leaves out the rest, which keep their place and alternative text. The
session drops surplus names again, since it alone knows how many places the
sheets used. A 65th sheet still refuses the page, because a missing sheet could
show what it should hide. The limit itself did not change, and no more requests
leave the browser than before.

## Cost in the sandbox

The first version made every page about 8% more expensive for the interpreted
renderer, even without a float, and a page of eight bordered tables ran out of
its work limit. The compiler had merged the new code into the loop that visits
each node. Keeping the large steps apart as functions fixed that. For the same
pages the work is now 5% lower for text, 1% lower for tables, and 3% higher for
3,000 plain boxes and 6% for 3,000 empty ones. The limit did not change.

## Result

Of 700 random pages with floats, 251 placed a word elsewhere than Chrome, and
16 do now. Most of these hold a box with its own margin that does not fit beside a
float at the very top of its parent. Two differences are older: how a table
shares surplus width between declared columns, which [ADR 256](256-table-widths.md)
corrects, and how a table is placed in a flexible row. No new dependency, permission or resource.
