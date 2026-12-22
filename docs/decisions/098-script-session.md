# 098 · Fixed inputs and frames for one script document

**Test only · 2026-12-22 · M5 · J01–J03, S02–S03**

J1 needs frames at task boundaries from the isolated worker, and J2 needs
a callback that native navigation can interrupt. The [worker](023-script.md)
returned one exit status per case, so neither could be observed outside it.

Add a `session` mode for four compiled fixtures. A [message](../../crates/script/src/wire.rs)
is 16 bytes and names a document, an operation and one of three actions:
open, run the fixture's one compiled input, or run one timer turn. The
reply repeats both numbers with flags and two counts. It may be followed by
exactly one 320 × 100 frame. No length, text, URL, coordinate or body can
be expressed. The [worker](../../crates/script/src/session.rs) paints after
the task and its promise jobs, and exits on a gap, a repeat or another
document. A failed task sends no frame.

The [host slot](../../crates/script/tests/host/slot.rs) accepts only the
outstanding operation of its current document. Document numbers never
repeat. Replacement first retires the number and pixels, then kills and
reaps the old worker. The Linux test, the signed Mac check and the
[native test](../../tests/macos/script/ScriptStage.swift) compile the same
decoder and slot, so the Mac test cannot pass on a looser rule.

The host code lives under `tests`. Browser.app links none of it and
bundles no worker. The native test shows frames in a view of its own
beside a real `ReaderWindow` and follows that reader's commits. This
proves document lifetime and shell response. It is not a product
integration and grants no scripting to the reader.

**Rejected.** Sending page input would open the path this gate keeps shut.
Returning frame hashes would hide the late frame that the test must refuse.
Connecting the worker to ReaderPage would put a script route in the app
before public scripting is approved.
