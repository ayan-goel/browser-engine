# 218 · Bookmarked reading catalog

**Compiled fixtures only · 2026-12-23 · M5 · J01–J03, R03, R05, R08, S02–S03**

## One more document

Extend [ADR 098](098-script-session.md) with a fifth session name,
`catalog`. Compile the [authored HTML](../../crates/script/fixtures/catalog.html)
as one reviewed source, including its inline style and classic script.
The three essay titles and reading times are fictional. The page has
no links, external resources, form, fetch or storage. Never consult the
reader's bookmarks. Keep the original five [pins](../../crates/script/fixtures/SHA256SUMS)
and check the additional file before both worker runs.

A status-only case like the [reading queue](../verification/script.md#reading-queue-controls)
could check edits within a VM but could not test delivery after retirement.
Reuse the same 16-byte messages, slot and process owner. One compiled
input clicks the next button in document order, wrapping after the last.
The caller cannot supply an index, event, selector or source. Dispatch a
bubbling synthetic click so the page handles selection through one
listener. This leaves native input and coordinate routing untested.

## Selection and delivery

Use [scoped queries and dataset](208-dom-lists.md) to track one selection.
Replace the status child on each click. Cancel the previous preview
before scheduling a [virtual timeout](205-timer-turns.md). Its promise
job publishes the selected reading time before painting. Two inputs
without an intervening turn must produce only the second preview.
The DOM retains detached nodes until disposal under its existing budget.

Use [screen width matching](201-media-width.md) at the same fixed
320 CSS pixels as layout and paint. The compact rule fits the three
buttons between a heading and a status line. A wider default makes a
missing width observable. No resize action or device query is needed.
The [host checks](../../crates/script/tests/supervisor/session/catalog.rs)
use ordinary blocks with literal colors and dimensions. They share the
engine and pinned fonts but no page styles, script, VM or DOM. Matching
pixels test selection and delivery, with no claim of independent font
or renderer accuracy.

Retire the old document before accepting new pixels. Delay its complete
timer reply until the replacement awaits the same operation number.
The stale reply must leave the current request outstanding. Separately
deliver retired input and timer requests to fresh workers and require
silent refusal. Use the [existing supervisor and observer](../verification/script.md#catalog-session)
without changing permissions, deadlines, VM budgets or public gates.
Revert the case, width selection, checks and extra pin together.
No reader change or stored state requires migration.
