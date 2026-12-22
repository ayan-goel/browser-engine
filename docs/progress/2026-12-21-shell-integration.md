# Navigation, privacy and integration · 2026-12-21

## Signed profile relaunch

**2026-12-21 · Revision 0.16-relaunch.1 · M2 partial · P01–P04**

The [signed host](../verification/shell.md#signed-native-host) now runs three
times against one fresh test folder. Clearing before the first exit hid
whether saved tabs could survive for deliberate selection. The extra
launch costs another shell self-test but checks actual process separation
without changing the app or [Library policy](../decisions/044-native-library.md).
Ordinary and private windows visit the same guide. A private-only color
visit also distinguishes a leak of a numeric document key. The ordinary
label is a positive byte control for the private fragment and rejected
rename. A synthetic failed child diagnostic reproduced marker disclosure
in the harness. The driver now checks captured streams before reporting
any failure and exercises that order with a contaminated control.

The second process opens just the middle saved tab, queues Clear in the
same main-actor turn as a save and checks both revisions. A synced copy
of the pre-clear file simulates an abandoned complete replacement. The
third launch checks recovery and refusal of reads and edits against
truncated v1 and future headers in separate directories. This keeps fault
injection out of production code. The Rust children exit after file sync
before rename and after rename before directory sync. The latter uses the
real staging method and an explicit filesystem rename. A separate test
keeps the lock and substitutes a pipe for the final sync descriptor.
This forces an error after actual replacement without a volume fault.
Reload sees cleared tabs and the previous revision cannot save again.

**Evidence.** On x86_64 Linux and arm64 macOS 27.2.1, Rust 1.88
passed all 16 tests in `cargo test --locked --offline -p browser profile::`.
On that Mac with Swift 6.4.2, `make signed-host-test` passed the three
launches (76, 77, 0), marker checks, selection, queued clear, recovery
and invalid files. App Sandbox alone, the external controls, six denials
per launch and four retiring one-shot renderers passed. Re-running
`python3 tests/macos/verify-host.py` with the diagnostic regression
control passed against the same signed binaries. Linux browser formatting
and strict Clippy for browser tests without dependencies passed. The
documentation checker validated 76 files.

**Limits.** Offscreen test windows, synthetic records and captured host
output only. No personal profiles, system log inspection, migration,
power-loss simulation or native sync failure. Full workspace verification
remains separate. No production or gate change. See [remaining cases](../gates.md#m2--shell-and-privacy).

## Native fixture replacement

**2026-12-21 · Revision 0.16-async-shell.1 · M2 · B2, B5, B01–B09, B13, A01–A02, N01–N02**

The app now dispatches trusted fixture replacements from the real reader.
[ADR 051](../decisions/051-native-navigation.md) keeps the session on the main
actor and bounds work across windows. A detached job prepares with its own
painter. Waiting for it on the input stack would block stop and replacement.
Esc, denial and closure retire work, including a reader kept for reopen.
The [header](../../crates/platform-macos/Reader.h) carries a separate pending
label. Chrome and Library still use the committed URL. Existing tests and
signed-host callers wait for the requested delivery before inspecting state.

The initial C regression exposed an immediate history commit. A Mac check
then caught stale actions during same-address reload. Retire link actions
and pointer presses at commit because input can arrive after reload starts.
Early checks of late results also caught a legitimate resize from showing
the error banner. Finish layout before comparing frame generations so the
check still rejects any extra publication. The app creates its shared queue
on the main actor as required by Swift isolation.

On `15c3b9e` plus this change, with the same compiled fixtures and Rust 1.88,
[focused checks](../verification/shell.md#m2-provisional-navigation) passed on
x86_64 Linux (31 reader and bridge tests). On arm64 macOS 27.2.1, Swift
6.4.2, `make native-test` and the optimized reader self-test passed all eight
groups in unordered windows. Guide returned after color without changing the
frame or adding history. Stop, denial, retained close, background completion,
queue replacement and refusal, preserved scene and both stacks, simulated
idle loss and explicit recovery passed. The optimized build used only
`cargo build --release --locked --offline -p browser` and the Makefile's
Swift flags with `-O`. The signed host sources passed Swift type checking
with `HOST_PROBE`. Browser formatting, strict all-target Clippy, the single-engine
guard, documentation validation (77 documents) and the staged diff check passed.

This covers the delayed fixture path only. No visual changes, new external
input or gate changes. Native redirects, visible provisional indicators,
actual process termination and unclean relaunch review remain open.
The full workspace, signed launches and manual checks were outside this run.

## Integrated checkpoint

**2026-12-21 · Revision 0.14 · D0, G1–G4**

Main at `7a74813` passed 431 Rust tests on Linux and 434 on the development
Mac (Apple Silicon macOS 27.2.1, Rust 1.88, Swift 6.4.2). The native Library
passed ordinary and private window checks. Debug and optimized self-tests,
the separate signed host, interpreter probes, controlled broker and three
exact frame comparisons passed. The [revision history](../contracts/revisions.md)
and component logs below retain earlier failures, fixes and measured limits.

The browser opens three bundled pages. The [guest](../progress/2026-12-21-containment.md#guest-storage-denial)
cannot access the native host's filesystem. The [native control](../progress/2026-12-21-containment.md#worker-storage-probe)
still sees empty filenames across launches. Public activation needs a complete
signed launch review and the remaining [gate checks](../gates.md). No network
entitlement was added. QuickJS runs only controlled offline experiments.
No release or public compatibility claim.

The old chronological file mixed parallel workstreams. Splitting the detailed
records by subsystem keeps the current checkpoint short. Linked contracts,
implementation notes, verification recipes and archived results are separate.
The updated documentation check passed for all 75 documents, including
links and anchors, table structure and the decision index.
