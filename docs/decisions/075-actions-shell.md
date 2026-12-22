# 075 · Reader action controls

**Test only · 2026-12-22 · M2 · B11–B12, D01, N01–N02, S01**

Extend [055](055-fixture-actions.md) in a second [executable](../../tests/macos/host.mk).
Link the same Rust adapter and real AppKit reader sources, excluding
application startup and other self-tests. No switch in the app, signed
host or reader library can activate these controls. Test captures contain
only compiled fixtures. All [action effects](033-offline-actions.md) stay
in memory.

## Which page can act

The [test application](../../tests/macos/actions/shell/ActionHost.swift)
substitutes a key window without ordering one. Each of the two Rust slots
represents one window's selected tab, one ordinary and one private. Observe
the actual ReaderTab after AppKit dispatch. On selection or commit, replace
its action document even if the address repeats. This conservative rule
also revokes on a change to the tested fragment. Keeping background tab
identities would require a second registry with independent teardown.
This harness cannot cover multiple concurrent windows of the same mode.

Match the selected page snapshot against fixed address tags. Require Rust
to echo the exact key it bound before exposing actions. The editor, title
and provisional address cannot supply an origin. All bundled fixtures
share one origin. Observe pending and failed frames before accepting
another input. Blur, stop and window close retire work through Rust.
A final private close also clears completed private entries.

## What a click proves

A synthetic `performClick` must reach its actual button target during
the call. Require an attached, current control in the selected window
and a matching committed page. Consume the input once in the synchronous
workflow and discard it on return. A bare selector or invocation of a
request method cannot stand in for the click. Keep the original
[standalone tests](../verification/shell.md#offscreen-action-workflows)
for deliberate injections, including stale replies that the shell
blocks before Rust. Direct bridge calls remain trusted test code.

Physical user intent, desktop focus and events outside this fixed
dispatch sequence remain unverified. No system input, external app,
network, chooser, download or profile authority is required.
