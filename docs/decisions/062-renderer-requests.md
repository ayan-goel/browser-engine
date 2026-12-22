# 062 · Signed client packets for the styled fixture

**M4 · Test only · 2026-12-22 · A03, S01–S03**

The [original replay](049-launch-study.md#styled-fixture-replay) selected
a request by number inside the launcher. That left client-to-launcher
transfer untested. Send complete packets for the three styled rows over
the existing [signed connection](050-launch-identity.md). Keep the fixed
first-tab measurements and oversize control on their original method.

The build seals the [generated requests](../../crates/protocol/examples/launch-page.rs)
in both bundles. The launcher compares the entire received packet against
its local copy before advancing the sequence. This binds even the resource
bytes without another decoder or a new source of authority. Forward the
received bytes to the child. The launcher still selects the job and output
size independently. Only the client holds the reference replies.

A rejection leaves the expected row pending. Once admitted, a row is
consumed even if signing or launch fails. Distinguish packet rejection
from a failed child so a bad request that reaches a worker fails the study.

The extra signed copies and comparison cost space and time. Foundation
allocates and decodes XPC data before either Swift endpoint can enforce
lengths. The study assumes trusted, unchanged local builds. It cannot
establish safe pre-allocation bounds for arbitrary senders. Keep public
loading disabled and verify any future transport separately.

[ADR 067](067-bounded-pipes.md) replaces the archived Data arguments with bounded read-only pipes.
