# 259 · Static form boxes

**Offline fixtures · 2026-12-26 · M6 · R05–R06, R08–R09, X1, S03, V01–V04**

Extends [static controls](210-form-paint.md) and closes the plain-text gap
in [page details](257-page-details.md).

## Choice

A closed select occupies one box. Showing all its options as ordinary
content put unrelated text on later lines. Reserve the widest caption
and space for an arrow, even when the initial choice is short. Mark
the arrow as generated so it stays out of search and copying.

Use the nonempty label attribute or direct text of each option, including
options inside groups. The last selected option wins in a single-choice
control. A closed box without one shows the first enabled option. A list
can have no selection. Only a multiple list can highlight several rows.
Measure captions in sequence. An extra pass for the winning selection
avoids holding every caption in memory.

A textarea lays its text out separately with the ordinary line breaker.
A single run would lose hard breaks and wrapping. Keep its own line
positions, stop after a hard break below the box and discard lines below
the clip from both paint and text. One long soft-wrapped line can still
need layout beyond the clip. Input, font and worker limits still apply.

## Comparison and limits

Chrome on Linux confirmed the selection rules, border-box sizing for
both types of select and pre-wrapped, content-box textareas with two
rows and twenty columns. The [fixture contract](../contracts/rendering.md#static-form-controls)
uses the bundled fonts and fixed gutters. No native menu, group headings,
scrollbars, per-option CSS, validation, editing or submission. No change to
the script worker, storage, browser chrome or network grants.

Run the [form checks](../verification/rendering.md#offline-form-paint).
