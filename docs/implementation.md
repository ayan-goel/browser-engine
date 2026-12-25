# Implementation map

The [Makefile](../Makefile) packages the same executable used by the
[standalone reader](../crates/platform-macos/main.swift). The app has a new
container identity and [sandbox entitlement](../crates/platform-macos/Bundle/Browser.entitlements).
It has no network or user-selected file entitlement. A separate
[Open File package](implementation/shell.md#open-file) holds one read-only file right.

1. [Fixture resolution](../crates/browser/src/site.rs) normalizes a reference,
   drops the fragment for lookup and admits only compiled document bytes.
2. [HTML](../crates/engine/src/html) decodes UTF-8, builds tokens and constructs
   a bounded arena. A document generation prevents stale handle reuse. The
   [tree builder](implementation/rendering.md#html-tree) repairs omitted and
   misnested tags.
3. [Layout](../crates/engine/src/layout) measures runs, wraps at soft breaks and
   retains link fragments and anchors. The [display list](../crates/engine/src/layout/display.rs)
   drives both [paint](../crates/engine/src/paint.rs) and reverse hit tests.
4. [Reader](../crates/browser/src/reader.rs) prepares a replacement before
   [history](../crates/browser/src/history.rs) commits. Fragment moves keep
   the document. The [viewport](../crates/browser/src/reader/viewport.rs)
   maps clicks into CSS pixels once and clamps scrolling after reflow.
5. The [bridge](../crates/browser/src/bridge.rs) owns C-compatible text and
   geometry until [Swift](../crates/platform-macos/ReaderBridge.swift) copies
   and releases it. The [view](../crates/platform-macos/ReaderPage.swift)
   presents Rust pixels and invalidates the backing image on scale changes.
   Stale generation numbers cannot address newer frames.
6. The [shell](../crates/platform-macos/ReaderWindow.swift) owns independent
   [tabs](../crates/platform-macos/ReaderTab.swift) in one [column](../crates/platform-macos/TabRail.swift) and attaches the selected
   reader to a clipped viewport. Their [pictures](../crates/platform-macos/Miniatures.swift) come from a
   [copied layout](../crates/browser/src/bridge/sketch.rs) painted on a worker. [Menus](../crates/platform-macos/ReaderMenu.swift)
   route actions through the key window. The [address editor](../crates/platform-macos/ReaderAddress.swift)
   hands submitted text to the [Rust classifier](implementation/shell.md#address-entry)
   through the reader. AppKit window restoration stays off.
7. [Text interaction](../crates/platform-macos/ReaderText.swift) uses a
   [UTF-16 projection](../crates/platform-macos/TextMap.swift) of the Rust
   display list for drag selection, [find](../crates/platform-macos/ReaderFind.swift)
   and [accessible links](../crates/platform-macos/ReaderAccessibility.swift).
   The reader supplies prefix widths for selection boundaries.

See [progress](progress.md) for demonstrated behavior and [the spec](../SPEC.md)
for remaining work.

## Component guides

- [Shell, navigation and records](implementation/shell.md)
- [Style, layout, decoding and paint](implementation/rendering.md)
- [Resource policy and transport](implementation/network.md)
- [Isolated document rendering](implementation/renderer.md)
- [Script fixtures](implementation/script.md)
