# 204 · Listener lifetime and live classes

**Compiled fixtures only · 2026-12-23 · M5 · J01–J02, R03, R05, R08, S03**

Extend [the offline worker](023-script.md) and [delegated dispatch](084-mdn-delegation.md)
with one [authored case](../../crates/script/src/page/actions.rs).
The existing supervisor requires silent success under the same watchdog.
Keep the four [session fixtures](098-script-session.md), the pinned MDN
pages and the VM limits unchanged. No new host function, message, source
input, request or reader integration.

## Dispatch

Each wrapper owns an ordered set of registration records in the VM.
Look up the exact type, function and capture flag at registration and
removal. A duplicate cannot change the original once option. Take a
shallow snapshot for each invocation on the fixed ancestor path. Check
record membership before calling and delete once records before entering
the callback. A callback removed then re-added has a new record. It
cannot run from the old snapshot. Copying functions alone would keep a
removed callback eligible. Iterating the live set would admit new records
to the current invocation. This costs a linear identity search at
registration and a temporary array per invocation.

Track active dispatch and both stop flags by event identity. A nested
event has its own flags. Refuse re-entry with the same active event
before changing the target. A regular stop permits the remaining calls
in the current invocation. An immediate stop ends it. Clear both flags,
active status, phase and current target on every exit, including a
throw. Preserve default prevention. Fixture exceptions still propagate
to the caller. No general listener objects or browser exception reporting.

## Class attributes

Build a [live token list](../../crates/script/src/dom/classes.js) once
per wrapper. Re-read the native class after argument conversion, which
can run fixture code. Splitting into an ordered set on each operation
costs a scan and temporary storage but keeps className and direct edits
in sync without a second mutable copy. Use the same five HTML spaces as
the engine. Membership compares exact tokens. Reject empty tokens and
embedded separators before applying any change in the batch.

Serialize an edited set once with single spaces. Leave identical bytes
alone and preserve an absent attribute on an empty result. A forced
toggle that already matches leaves even noncanonical spacing alone.
Use the existing checked setAttribute path for all writes. A local
token change cannot survive a refused document edit. Named errors cover
the fixture cases without adding a DOMException implementation.

Compare the [rendered states](../verification/script.md#offline-dom-actions)
against static declarations with the same painter and an independent
background sample. This checks dirty frames and class selection. It
does not establish full DOM compatibility or target sandbox enforcement.

[ADR 282](282-document-ready.md) adds document readiness events before the one-shot timer phase.

[ADR 284](284-element-ancestors.md) uses the same simple selector rules for live ancestry, independently of event paths.

[ADR 300](300-class-replacement.md) adds live item reads, raw value access and ordered replacement.
