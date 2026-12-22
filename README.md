# Browser Engine

A macOS browser for exploring how the web works. Browse live websites in
WebKit or open the offline reader to see an independent Rust engine turn
HTML into text, links and scrollable pages.

**M1 verified · M2 and M3 in progress** · [Specification](SPEC.md) · [Progress](docs/progress.md) · [Architecture](docs/implementation.md)

## Run the browser

Use an Apple Silicon Mac with Rust 1.88 or newer and Apple Command Line Tools.
The current build targets macOS 14 and later. Testing so far covers macOS 27.2.1.

```sh
make browser
open target/Browser.app
```

Press **⌘L** and enter an address. Bare hosts use HTTPS. To enable search,
open **Browser → Settings** and enter an HTTPS search endpoint that accepts
a `q` parameter. Search and session restoration are off by default.

| Action | Shortcut |
| --- | --- |
| New tab, close tab, reopen eligible tab | ⌘T · ⌘W · ⇧⌘T |
| New window, new private window | ⌘N · ⇧⌘N |
| Back, forward, reload | ⌘[ · ⌘] · ⌘R |
| Find, bookmark, downloads | ⌘F · ⌘D · ⌘J |
| History, bookmarks | ⌘Y · ⇧⌘B |

This is a locally signed development build. [Open checks](docs/progress.md#remaining-m2-checks)
include real process-loss recovery and manual file-panel workflows.

## Try the Rust engine

Choose **File → Open Offline Reader** or run `make run` for the standalone
reader. Resize the window, follow a wrapped link, then go back. Tab and Return
also work. Use ⌘+, ⌘− and ⌘0 to zoom in, zoom out and reset. Try the missing link to see how navigation failures preserve the page.

The Rust engine currently reads two bundled documents. Public websites, author
CSS, images and JavaScript are outside its implemented subset.

## Verify and contribute

Run `make check` for Rust formatting, Clippy and unit tests. Run
`make native-test` and `make web-test` from a logged-in graphical session.
Keep the playback window visible. The separate `make network-smoke` target
visits example.com in a temporary private WebKit window.

See the [verification guide](docs/verification.md), [decision records](docs/decisions/README.md)
and [contributor rules](AGENTS.md). Update [SPEC.md](SPEC.md) and the
[progress log](docs/progress.md) together with every change.
