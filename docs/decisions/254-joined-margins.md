# 254 · Joined margins

**Offline fixtures · 2026-12-26 · M6 · R05–R06, R08–R09, X1, S03, V01–V04**

Extends [flow roots](155-flow-root.md), which left margins between a parent
and its children for a separate review.

## Problem

Every box kept its first and last child's margins inside. A paragraph in a
list item, a heading in a header and nested quotes stood too far apart, and a
background reached above its first line. Compared with Chrome on 600 random
nested pages, 329 placed some line elsewhere.

## Rule

Follow [CSS 2.2 section 8.3.1](https://www.w3.org/TR/CSS22/box.html#collapsing-margins).
A box shares its top margin with its first child when no border, padding, line
or independent context separates them, and its bottom margin with its last
child when its height is automatic. Empty boxes let all of it through.

Browsers join the last margin when a minimum or maximum height changes
nothing. The text of CSS 2.2 asks for a zero minimum. We follow the browsers.

A box that clears floats starts below them or at its own margin, whichever is
lower. The two used to add up.

## Reading ahead

The final top of a box depends on margins further down. Floats, markers,
anchors, fills and positioned boxes need it as soon as the box opens. So the
box [reads its first descendants' styles](../../crates/engine/src/styled/boxes/leading.rs)
until something ends the shared margin. Boxes on that path take the same top
and do not read again, so each node is read at most once.

- **Move everything afterwards.** One pass without reading ahead, but each
  kind of placed item needs its own correction. A missed one is a wrong hit.
- **Lay out twice.** Simple and twice the cost for every page.

On 90,000 elements under 190 levels, the worst page measured, layout went from
0.24 to 0.43 seconds on Linux. Five other hostile pages took the same time or less.

## Result

Of 600 random pages with floats, 9 still differ from Chrome, and of 600
without, 11. All combine negative margins, limited heights or empty boxes that
clear floats. Items without any text also differ, where Chrome gives the marker a
line. Boxes that could sit beside a float still move below it, as before. No
new dependency, permission, resource or limit.

The index and guide benchmark pages lose 16 px at both widths, where `body`
now shares its first child's margin. Color and the generated rows keep their
heights. Older reports keep [their own baselines](../../benchmarks/native.py).
