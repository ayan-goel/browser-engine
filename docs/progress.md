# Project progress

**Current stage** · M1 verified on the development Mac. M2 partially verified. M3 underway.

Read [the milestone gates](../SPEC.md#milestones) for acceptance criteria and
[the decision index](decisions/README.md) for rationale. Newest entries come first.

## Reader zoom

**2026-12-21 · Revision 0.5a · B05, R08–R09 · Partial R5**

Standalone reader zoom now reflows at the CSS viewport width. Integer zoom
steps avoid drift. Keeping history offsets in CSS pixels simplifies reflow,
at the cost of transforming viewport input, cursor rectangles and scrolling.
Display scaling remains independent. The focused Rust test first failed on
unchanged geometry. After implementation, `make check` passed 34 tests on
Linux Rust 1.88.0 and `make native-test` passed on arm64 macOS 27.2.1,
including a zoomed link click after scrolling and reset to original geometry.
Physical display switching and pixel comparisons remain open.

## Restart baseline

**2026-12-21 · Revision 0.5 · Planned** — G1–G4, M2–M6.

The owner resumed implementation. The [plan](../SPEC.md#implementation-plan)
separates portable reader checks from native host verification. This lets R3 and
image decoding proceed without treating an unfinished WebKit workflow as a
reader dependency. Integration still needs a logged-in Mac.

Fresh main at `ff739d5` contains the referenced sources and fixtures. Both
SHA-256 checks passed, local documentation links and anchors resolved and
`make check` passed on Linux x86_64 with Rust 1.88.0 (9 browser and 23 engine
tests, locked dependencies). No native checks rerun in this baseline.
Next, exercise M2 recovery and develop M3 against deterministic local inputs.

## WebKit host

**2026-12-21 · Revisions 0.3–0.4 · Development checkpoint**

The [implementation map](implementation.md) describes the source and state
ownership. `make browser` built the optimized development app. Strict signature
verification and Info.plist validation passed. The inspected entitlements were
App Sandbox, outbound client networking and user-selected file access.

### Final verification

The final `make web-test` completed with exit code 0 on arm64 macOS 27.2.1.
The WebKit window was on the active Space, unoccluded and active. All enabled
integrated assertions passed, including the mandatory end-of-playback event.
Earlier background runs stalled. The suite remains sensitive to desktop focus.

| Area | What was exercised |
| --- | --- |
| B1–B2 | Independent windows and tabs, address drafts, keyboard commands, Find in both directions, zoom, policy rejection, stale callbacks and completed titles. |
| B3 | SQLite Library search, rename, deletion and clearing. Real WebKit inline download, exact bytes, quarantine metadata, destination refusal, collision and cancellation cleanup. |
| B4 | Active-link, popup, upload origin and permission policy decisions. Unsupported capture requests are denied. |
| B5 and S1 | Outside sentinel read denied, in-container write permitted, stale navigation rejected and termination delegate called directly. |
| B6 | Synthetic sign-in form, session continuity, 800 samples of offline audio and real-time completion of a muted 100 ms WAV. A second signed process recovered a unique test cookie and saved session. |
| P1–P2 | Private store separation, final private close, filtered restore, scroll capture and restoration, expired callbacks, transaction rollback, newer schemas and corrupt snapshots. |
| Live HTTPS | The signed test app's `--network-smoke` path loaded example.com in an ephemeral window, verified its title and body and found visible text. No real accounts were used. |

### Remaining M2 checks

- Exercise actual WebKit process loss during a load and while idle. The injected
  delegate callback checks the handler only. Validate other tabs and recovery
  after a real unclean app exit.
- Exercise native Open and Save panels, user cancellation, collision handling
  and Finder reveal with user-selected files. The automated download test
  injects the destination inside the test container. External volumes and
  public downloads have not been validated.
- Verify VoiceOver, redirects, certificate failures, real permission prompts,
  site-data clearing and a complete daily workflow. The automated cases cover
  portions of these requirements. No general compatibility or release claim.
- M3–M6 remain unstarted. No external CSS or image support in Rust, isolated
  public renderer, custom JavaScript runtime, WPT results or performance baseline.
  No release signing, notarization or deployment was attempted.

### M2 component evidence

The local test bundle passed strict signature verification. Its sandbox denied
a known existing outside file and allowed temporary container storage. Real
WebKit simulated HTTPS loads and isolated cookie stores passed. The profile
suite exercised temporary SQLite data, private teardown, malformed snapshots,
transaction rollback and a newer schema. Download staging tests preserved
existing files on a collision and cleaned cancellation artifacts. See
[ADR 008](decisions/008-webkit-host.md).

Expanded checks then exposed a tab draft lost on reverse cycling and a timed-out
WebKit fixture. The signed shell retest passed after selecting text
directly in the existing field editor. Synthetic new-tab and article screenshots
were visually checked. The timeout was isolated to real-time audio on a hidden
WebKit view. Earlier direct and Launch Services attempts reported a ready
100 ms clip at time zero. A desktop-control attempt timed out. The harness now
allows up to 35 seconds for activation and retains the end-of-media assertion.
The final foreground run passed.

The title test initially stored host names. Deferring durable visits until
finish and allowing the title observer to run corrected the result. A stale
pending scroll offset also needed generation validation. The first public
Find test assumed a matching heading. The live page lacked that element, so
the check now verifies the title separately and searches actual body text.

The download harness exposed an intermittent cancellation race. Waiting for
the writer to close passed nine consecutive focused runs. WebKit still emitted
three `sandbox_extension_issue_file failed for : 2` diagnostics on the final
inline download run. The file, quarantine and cleanup assertions passed. The
cause of the diagnostics is unresolved.

## Offline reader

**2026-12-21 · Revision 0.2 · R1 and R2 passed** on the development Mac.

### Toolchain and local navigation

Rust 1.88 and Swift 6.4.2 are installed on arm64 macOS 27.2.1. Cargo resolved
the lock offline. Swift type-checked AppKit and the bridge header. Four focused
Rust tests passed for exact fixture lookup, relative links, fragment identity,
Back/Forward, denied navigation and branch replacement. URL parsing uses the
url crate instead of path concatenation. Keeping history changes provisional
until the page is ready prevents a broken link from losing the forward stack.

### R1 and R2

The two original documents in `tests/fixtures/` have verified checksums. Byte,
irregular and whole input agree on tokens, tree, visible runs and links. The
immutable arena rejects foreign handles. Tests caught decoded-size expansion
after NUL replacement, run-width differences from kerning, a wrap crossing an
inline style boundary and an error disappearing when the banner caused a resize.
Each has a regression test. `make check` passed formatting, strict Clippy and
32 tests (23 engine and 9 browser). The reader links AppKit without WebKit.

[ADR 007](decisions/007-reader.md) covers the static bridge. Incremental UTF-8
decoding feeds a bounded normalized buffer before tree building. The parser
implements a subset of named references and error recovery. No progressive
paint, DOM mutation, full HTML5 correction, CSS or public pages. Layout wraps
at ASCII whitespace. Preformatted and unbreakable text can clip.

### Native checks

Debug and optimized AppKit self-tests passed scroll, reflow, keyboard and mouse
activation, fragment targeting, history, recovery and raster checks. Inspecting
the first capture exposed page drawing over the toolbar, then an oversized Back
button. Clipping to the viewport, an opaque toolbar background and fixed control
widths corrected both. Composited pixel and sizing tests now guard the result.
Verified the final release capture visually. No tests on other macOS versions.

## M0 design baseline

**2026-12-21 · Spec revision 0.1 · Documentation only**

### Changes

- Established [SPEC.md](../SPEC.md) as the current contract, with separate gates
  for an offline reader, everyday WebKit browsing, styled documents, isolated
  network access, scripting and broader compatibility.
- Added the [README](../README.md), [contribution rules](../AGENTS.md),
  [documentation workflow](README.md) and [acceptance cases](verification.md).
- Initialized the repository on main and created a private GitHub repository
  named after the workspace. Private visibility preserves the option to publish
  publicly later without disclosing the initial design by default.

### Choices

The proposed [platform](decisions/001-scope.md) and [engine selection](decisions/002-engine-selection.md)
keep the custom engine independently testable while targeting everyday use early.
[CPU rendering](decisions/003-rendering.md), [staged isolation](decisions/004-isolation.md)
and [separate data stores](decisions/005-storage.md) define the initial technical
boundaries. [Maintenance rules](decisions/006-maintenance.md) keep the current
contract and historical evidence synchronized. Library versions, file-size limits
and resource ceilings have no runtime validation yet.

### Evidence

The staged diff contained only 13 Markdown files. Local links and anchors,
heading levels, table column counts, the decision index and the mapping of all
26 acceptance cases to milestones passed structural checks. The staged whitespace
check passed. These checks cover the documentation only. M1–M6 are unstarted.
No build, runtime test, benchmark, website compatibility check or security review
has run.

### Next

Await owner direction before starting implementation. The first proposed outcome
is the offline reader in M1. The [open questions](../SPEC.md#open-questions)
identify which choices need resolution before each stage.
