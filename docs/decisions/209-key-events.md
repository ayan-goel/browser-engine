# 209 · Synthetic keyboard and input events

**Compiled fixtures only · 2026-12-23 · M5 · J01–J03, S03**

Extend the [offline worker](023-script.md) with one fixed case,
`key-events`. Use [the existing dispatcher](204-dom-actions.md) for
both event families. Each constructor enters the same Event state map
through UIEvent, so capture, cancellation and cleanup have one owner.
Store a read-only copy of each supported field. Retaining the caller's
options would let later mutations change what a listener sees. Per-event
descriptors cost VM space but require no native handles.

Keep `isTrusted` false and the view null. Modifier states and composition
are fixture data. No keyboard layout, composition service, clipboard,
focus transfer or user activation is involved. These fields never
authorize a host action.

## Editing and task order

The [authored script](../../crates/script/src/page/key_events.js) asks
the field to dispatch keydown, then beforeinput if allowed. Only a
successful second dispatch permits the script to assign value through
the existing 8 KiB edit ledger. Send input after the write. Teaching
dispatch to edit on receipt of a synthetic event could double an explicit
edit or trigger a submission. The fixture must handle refusal itself.

Use [virtual time](205-timer-turns.md) and compare the rendered
trace after each task. Keep the form hidden so a control paint change
cannot change this event test. This leaves native typing and visual
editing untested. Require the old DOM owner to expire with nested timers
pending and the new copy to start idle. No new message, worker lifetime,
input source, network capability or timing allowance. See the
[reproduction steps](../verification/script.md#synthetic-keyboard-and-input-events).
