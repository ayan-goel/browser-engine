# Browser Engine

An offline browser for Apple Silicon Macs. Rust turns HTML and CSS into
pixels, including layout, TrueType glyphs and PNG, JPEG and GIF decoding.
The app opens three bundled pages. Public browsing and public scripts are disabled.
A separate `make local-browser` package can [open one local HTML file](docs/decisions/235-local-file.md).

## Run

Use macOS 14 or later, Apple Command Line Tools and Rust 1.88 or newer.

```sh
make browser
open target/Browser.app
```

Press ⌘L, enter `color.html` and press Return to compare three image
formats. Tab focuses a link and Return opens it. Esc cancels an edit
or stops a pending load. Retry repeats an eligible failed read.

| Action | Shortcut |
| --- | --- |
| New window or private window | ⌘N or ⇧⌘N |
| New, close or reopen a tab | ⌘T, ⌘W or ⇧⌘T |
| Switch tabs | ⇧⌘[ or ⇧⌘] |
| Back, forward or reload | ⌘[, ⌘] or ⌘R |
| Find, next or previous match | ⌘F, ⌘G or ⇧⌘G |
| Zoom in, out or reset | ⌘+, ⌘− or ⌘0 |
| Bookmark or open Library | ⌘D or ⇧⌘L |

## Local records

History and Saved Tabs start off. In Library, enable either separately.
Removing a visit also removes matching saved and recently closed tabs.
Open tabs and bookmarks stay intact. Private windows have no Library.

## Verify

Run `make check` for component tests. On Linux, the [broker process
tests](docs/verification/network.md#controlled-broker-descriptors) require
glibc 2.34 or later. On a logged-in Mac, install the
Wasm target with `rustup target add wasm32-unknown-unknown`, then run
`make verify` for the signed development checks.

[Roadmap](SPEC.md#milestones) · [Build policy](docs/decisions/013-one-engine.md) ·
[Progress](docs/progress.md) · [Verification](docs/verification.md) · [Contributing](AGENTS.md)
