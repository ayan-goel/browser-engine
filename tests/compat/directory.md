# Directory rows

The [12 native examples](../../crates/engine/tests/directory.rs) are
original offline folder names. Count each selector once. Place the
visible section first, second or third in rotation. The other two
siblings are hidden elements and still count. A comment before the
folder does not. The link is the section's
only child. Match both the folder attribute and the positional test
before applying a hue and emergency wrapping to that link.

Keep the same computed styles while shrinking from 100 to 60 CSS px.
Ten pixels of padding on each side leave room for eight letters, then
four. Each ASCII letter advances 10 px. Each line is 20 px high.
The first line starts at 10 px. The second line contains the suffix
shown below. Start alignment keeps x at 10, end alignment subtracts
the suffix width from 50 and center splits the spare space equally.
Require the expected fill on both fragments and check the first
and last half pixels inside and outside the second link rectangle.

| Name | Suffix | Left edge | RGB |
| --- | --- | ---: | --- |
| inbox | x | 10 | ff0000 |
| drafts | ts | 30 | ffff00 |
| invoice | ice | 15 | 00ff00 |
| weekly | ly | 30 | 00ffff |
| issues | es | 20 | 0000ff |
| reading | ing | 20 | ff00ff |
| notes | s | 25 | ff0000 |
| archive | ive | 10 | ff00ff |
| payroll | oll | 20 | ffff00 |
| attach | ch | 20 | 00ffff |
| teams | s | 40 | 00ffff |
| review | ew | 10 | 0000ff |

The [guest check](../../crates/isolator/tests/directory.rs) uses
six digits in the bundled face at 20 px. Use the same color for
the text and its background to check every pixel and link target.
When the style element applies, the first four digits fill x in
[10, 50) and the other two fill [30, 50) with end alignment or
[10, 30) without it. Both lines are cyan and 24 px tall. Blocking
the style element gives one red line from 10 through 69. The
overfull line has no spare width regardless of the style attribute.
Require byte equality with native before comparing the independent
regions. These four masks add no new corpus observations.

## Reading list

A second [guest check](../../crates/isolator/tests/directory.rs) puts
six digits in the current link and two in an archived link. A linked
sheet sets 64 px border boxes, 4 px of padding on each side and an
8 px advance. The style element selects a direct child with either
the entry or note class and excludes archived notes. It supplies a
20 px serif shorthand with 24 px lines, 8 and 16 px inline padding
and 2 and 4 px block padding. Only the attribute changes the start
inset to 18 px. The active digits advance 10 px when the element
rule applies. A final partial line stays at the start edge.

| Blocked inline sources | Start x | Top y | Line height | Red widths | Archive y |
| --- | ---: | ---: | ---: | --- | ---: |
| Neither | 18 | 2 | 24 | 30, 30 | 54 |
| Element | 18 | 0 | 20 | 40, 8 | 40 |
| Attribute | 8 | 2 | 24 | 40, 20 | 54 |
| Both | 4 | 0 | 20 | 48 | 20 |

Require a blue archive exactly 16 px wide from x = 4 and 20 px high.
For both offsets, 0 and 13 px, compare the native and guest replies,
then check every color and destination against the table. The attribute
and element may each move the archive by changing the preceding
line count. Neither may restyle the archive. These runs are additional
integration checks and add no local or pinned observations.
