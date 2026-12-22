# Implementation map

This describes the 2026-12-21 development snapshot. [SPEC.md](../SPEC.md)
defines the intended behavior. [Progress](progress.md) separates observed
results from remaining acceptance work.

## What runs where

| Entry point | Responsibilities |
| --- | --- |
| [Makefile](../Makefile) | Build the standalone reader, local browser bundle and separate signed test app. |
| [Reader launcher](../crates/platform-macos/main.swift) | Launch the Rust reader without linking WebKit. Run native checks with `--self-test`. |
| [Browser launcher](../crates/platform-macos/Launcher/main.swift) | Start the AppKit delegate and main event loop. |
| [Browser checks](../crates/platform-macos/Checks/main.swift) | Exercise the sandbox, storage, WebKit and UI with a separate bundle identity. |

## From HTML to a clickable page

1. [The fixture resolver](../crates/browser/src/site.rs) normalizes references
   with the url crate. It removes the fragment for lookup and accepts exactly
   two document addresses. The bytes are embedded at build time.
2. [HTML processing](../crates/engine/src/html) incrementally decodes UTF-8,
   normalizes line endings and enforces input and output budgets. The tokenizer
   handles common references, attributes and raw text. The tree builder applies
   implied structure and basic element closure. Each arena owns a generation,
   so a handle from a discarded document cannot name a new node.
3. [Layout](../crates/engine/src/layout) applies built-in styles, handles lists
   and whitespace, measures complete runs through the host and wraps at soft
   breaks. A scene contains positioned text, anchors and link identities.
   Reverse hit testing uses the painted run bounds rather than the whole line.
4. [The reader](../crates/browser/src/reader.rs) handles resize, scrolling,
   keyboard focus, clicks and traversal. The [viewport](../crates/browser/src/reader/viewport.rs)
   maps window points to document CSS pixels before hit testing. AppKit applies
   the inverse transform while drawing, leaving backing scale to the system. A fragment keeps the existing document.
   The [history model](../crates/browser/src/history.rs) commits only after a
   replacement is ready, preserving both stacks on failure.
5. [The C bridge](../crates/browser/src/bridge.rs) returns a Rust-owned JSON
   snapshot. [Swift](../crates/platform-macos/ReaderBridge.swift) copies and
   releases it, then [AppKit](../crates/platform-macos/ReaderPage.swift) clips
   and draws the scene. Passing a complete snapshot simplifies ownership for
   small documents and adds copying on scroll. See [ADR 007](decisions/007-reader.md).

## From an address to a WebKit tab

- [Shell](../crates/platform-macos/Shell) owns one tab list per window, the
  address draft, focus, find, zoom, pending and failure labels, prompts and
  deferred session entries. Closing an eligible normal tab retains its URL
  for reopening. Clearing history invalidates pending and closed entries.
- [Web](../crates/platform-macos/Web) handles address parsing and each view's
  navigation and UI delegates. Navigation tokens exclude obsolete callbacks.
  Unsupported schemes fail locally. Explicit HTTP prompts offer an HTTPS
  upgrade. Eligible mail links require confirmation. The upload chooser checks
  the current HTTPS origin, main frame and navigation generation.
- [App](../crates/platform-macos/App) owns windows, menus, search settings,
  profile selection and transfer queues. A private session shares one
  nonpersistent WebKit store until its last window closes. A normal-profile
  startup failure offers private browsing without overwriting the database.
- [Profile](../crates/platform-macos/Profile) owns the Library window and
  SQLite schema. The normal database is `Browser/profile.sqlite` under the app
  container's Application Support directory. Version 1 stores visits and
  bookmarks in `items`, settings in `preferences` and a versioned snapshot in
  `sessions`. WebKit manages its own cookies and site data.

## State that can outlive a page

**Visits.** The address updates at commit. Durable history waits for an eligible
completed navigation and title observation, with a 500 ms fallback. A new
generation invalidates earlier writes. Automatic records strip query strings
and fragments and omit recognized authentication paths or token-bearing URLs.
This filtering is heuristic. An explicit bookmark shows the URL before saving.

**Recovery.** Normal session restoration is opt-in. Background destinations
load lazily. A running marker triggers a review after an unclean exit. A
350 ms delay coalesces saves. The active eligible tab in each normal window
is sampled once a second and on state changes. Only a numeric scroll offset
returns from an isolated WebKit content world. A forced exit can lose recent
changes. Clearing history revokes pending saves and scroll callbacks.

**Downloads.** Production uses a Save panel. The browser stages the transfer
in an app-owned directory and moves the completed file without overwriting a
collision. Cancellation waits for WebKit to release its writer before cleanup.
Recent records are held in memory. Closing the last private window cancels
private jobs. Files explicitly saved by the user remain on disk.

## Boundaries

The reader and WebKit run in different windows. They do not exchange page
state. The custom engine has no public network path. The app and test bundles
use separate local identities and the same [entitlements](../crates/platform-macos/Bundle/Browser.entitlements).
Local signing is for development. See [ADR 008](decisions/008-webkit-host.md)
for the tradeoffs and [remaining checks](progress.md#remaining-m2-checks).
