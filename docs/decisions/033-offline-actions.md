# 033 · Foreground decisions in the offline shell model

**Adopted for M2 fixtures · 2026-12-21 · B12, N01–N02, S01–S03**

## Who supplies intent

One [Actions](../../crates/browser/src/actions.rs) owner represents a trusted
shell with one foreground selection across ordinary and private tabs. Only
that owner receives a user gesture, changes selection or records the user's
reply. Each request reports one synchronous gesture or its absence. Never
derive a gesture from content, a pending request, a title or an IPC field.
The model cannot establish provenance of native events. No product bridge exposes it.
[ADR 055](055-fixture-actions.md) adds a separate native test executable.

Use the [reader](../../crates/browser/src/site.rs) to check a committed
address. Reject relative or noncanonical inputs even when they resolve to a
fixture. Derive the prompt origin from that document. A fragment may identify
a location but never appears in a prompt. The only handoff target is a fixed
mock viewer. Success consumes intent and has no further effect.

## One pending decision

Admit one prompt at a time. Keep opaque reference identities for the current
document in each tab and the outstanding request. Recheck both on reply and
use. Separate approvals for the same origin cannot substitute for one another.
Old handles retain only identity and prompt context. They cannot authorize a
replacement, even on a reload or a different shell with the same fixture.
Cancel on focus loss rather than resume a stale dialog. A failed navigation
keeps the old document but discards pending intent.

A queue could handle more concurrent requests but would retain intent across
focus changes. An origin permission table could silently grant another tab or
window access and complicate private teardown. The single pending slot and
16 live documents bound retained state and linear lookup at the scale of a
fixture restore set. The tradeoff is explicit refusal under contention and
a fresh user decision after interruption. This local identity scheme cannot
authenticate a process or cross an IPC boundary.

## Synthetic transfers

**Extension · B11–B12, P01–P04, S01–S03 · 2026-12-21**

Use the same slot for an approved chooser or destination decision. Dismissal,
unsafe names and refused destinations consume the grant. Once selected, a
compiled sample stays in the slot until a single delivery or revocation.
There is no directory or sibling lookup. Delivery cannot retract bytes that
have already been returned. The shell must supply synthetic data only.

Stage downloads in memory under a user-chosen text filename. Restrict names
to the [fixture subset](../../SPEC.md#browser-behavior) and reject ambiguous
inputs. Sanitizing or automatically renaming a file would change a destination
the user approved. Compare case-insensitively within a mode. The single slot
excludes concurrent writers during staging. Cancellation, interruption or
incorrect length drops the slot, including any bytes. Completion moves the
buffer to a quarantined item that can reveal only its name and size. The
quarantine is a type restriction. No OS label or Finder behavior is tested.

Keep ordinary and private items separate and in memory. A transfer clear
retires active transfer work and completed entries in the selected mode.
Closing its last live document also drops the private collection. Dropping
a buffer makes no secure erasure guarantee. Eight entries per mode and one
shared stage bound payload to 1,088 KiB across both modes. This excludes
large or parallel transfers. Temporary files would exercise more failure
paths but need a separate review of directory ownership, atomic no-replace
writes, platform quarantine and cleanup after crashes. File access, public
transfers and real handoff remain disabled.
