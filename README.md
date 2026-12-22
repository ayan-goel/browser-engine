# Browser Engine

A browser for Apple Silicon Macs. Rust parses HTML and CSS, lays out text,
decodes PNG, JPEG and GIF images, and rasterizes TrueType glyphs into a
CPU framebuffer. The offline build includes three pages.

Use macOS 14 or later, Apple Command Line Tools and Rust 1.88 or newer.

```sh
make browser
open target/Browser.app
```

Use ⌘N or ⇧⌘N for a normal or private window. Open and close tabs with ⌘T
and ⌘W, switch with ⇧⌘[ / ⇧⌘] and reopen the last eligible tab with ⇧⌘T
in the same normal window. Closing the last tab closes its window.

Press ⌘L, type `color.html` and press Return to compare three image formats.
Esc discards a draft. Leaving the field shows the committed address.
With the page focused, Esc stops a pending load. Retry repeats an eligible
failed read without discarding the current page.

Tab focuses a link and Return opens it. Use ⌘[ and ⌘] for history, ⌘R to
reload and ⌘+, ⌘− or ⌘0 for zoom. Drag across text to select it or use ⌘A,
then ⌘C to copy. Find with ⌘F and move between matches with ⌘G or ⇧⌘G.
Public browsing and scripts are disabled.

In a normal window, press ⇧⌘L for Library or ⌘D to review the exact page
before bookmarking. Search bookmarks by address or name. Under History,
turn on Record history for future page changes. Choose Remove… beside a
visit to review the full address. Confirming also removes matching saved
tabs and recently closed tabs that contain that page. Open tabs and
bookmarks stay intact. From Library, press ⌘2, narrow the search to one
visit and press ⇧⌘R to review. Esc cancels and ⌘Return confirms.

Under Saved Tabs, enable saving, then choose Save This Window and review
the list. Select Open to restore one page in a new tab. Both settings
start off. Clear History also removes saved and recently closed tabs
across windows. Private windows have no Library access.

Run `make check` for portable tests. For the [full suite](docs/verification.md)
on a logged-in Mac, add the Rust target with `rustup target add wasm32-unknown-unknown`
and run `make verify`. The app is locally signed for development.

[Roadmap](SPEC.md#milestones) · [Build policy](docs/decisions/013-one-engine.md) ·
[Progress](docs/progress.md) · [Contributing](AGENTS.md)
