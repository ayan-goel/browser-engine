# Browser Engine

[**Watch the demo**](https://ayan-goel.github.io/browser-engine/) · [Run locally](#run)

Browser Engine is a native web browser for Apple Silicon Macs. It uses a
from-scratch Rust rendering engine to turn HTML and CSS into pixels in an
AppKit window. The engine handles layout, text selection, TrueType glyph
rasterization, and PNG, JPEG, and GIF decoding.

![Hacker News open in Browser Engine](docs/images/hacker-news.webp)

## Live sites

The local signed build opens ordinary public HTTPS pages. You can follow
links, go Back and Forward, search from the address field, and use many
sites' own search boxes.

| | |
| --- | --- |
| ![A Wikipedia article](docs/images/wikipedia.webp) | ![BBC News](docs/images/bbc.webp) |
| ![A GitHub repository](docs/images/github.webp) | ![The search sheet over python.org](docs/images/site-search.webp) |

Pages run their JavaScript before they are drawn, so sites that build
themselves in the browser appear, and menus and tabs answer a press. Typing
into a page and signing in are not supported, and system fonts replace web
fonts.

## Inside the browser

- **Rendering.** The engine parses HTML and CSS, computes styles, lays out
  text, tables, and form controls, and paints the result. Links, selection, and
  find-in-page use the same layout geometry.
- **Desktop app.** AppKit provides windows, tabs, and the address field. The
  browser handles navigation, zoom, bookmarks, and opt-in history and saved
  tabs. Private windows keep their records out of the Library.
- **Networking.** The engine separates fetching from rendering. A broker
  handles resource requests and is the only part of the app with network
  permission. It checks certificates with webpki and macOS.
- **Scripting.** QuickJS runs the scripts of each page in a process of its
  own, without files or network. They can read data from the same site
  through the broker, [without cookies](docs/decisions/328-page-scripts.md).
  If they fail, the page shows as its server sent it.

## Run

Use macOS 14 or later, Apple Command Line Tools, and Rust 1.88 or newer.

```sh
make browser
open target/Browser.app
```

The default build opens bundled pages offline. Press ⌘L, enter `color.html`,
and press Return to compare the three image formats. Tab focuses a link and
Return opens it. Esc cancels an edit or stops a pending load.

On the development Mac, `make https-browser` builds the local signed
[HTTPS app](docs/verification/network.md#reusable-https). The network
worker requires both webpki and macOS server trust. It uses local
revocation information and makes no per-site status requests.
Keep this build private.

Type words in the address field to search with DuckDuckGo. On a page, click
a supported [site search](docs/decisions/321-back-and-search.md) field, check
the destination in the window sheet and press Return. Never enter credentials
or payment details.

Use `make local-browser` to build the separate package that can
[open one local HTML file](docs/decisions/235-local-file.md). See the
[specification](SPEC.md#milestones) for the public browsing and scripting gates.

| Action | Shortcut |
| --- | --- |
| New window or private window | ⌘N or ⇧⌘N |
| New, close, or reopen a tab | ⌘T, ⌘W, or ⇧⌘T |
| Switch tabs | ⇧⌘[ or ⇧⌘] |
| Back, forward, or reload | ⌘[, ⌘], or ⌘R |
| Scroll a wide web page sideways | Horizontal wheel or ← / → |
| Find, next, or previous match | ⌘F, ⌘G, or ⇧⌘G |
| Zoom in, out, or reset | ⌘+, ⌘−, or ⌘0 |
| Bookmark or open Library | ⌘D or ⇧⌘L |

History and Saved Tabs start off and can be enabled separately in Library.
Removing a visit also removes matching saved and recently closed tabs.

## Verify

Run `make check` for component tests. On Linux, the [broker process
tests](docs/verification/network.md#controlled-broker-descriptors) require
glibc 2.34 or later. On a logged-in Mac, install the Wasm target with
`rustup target add wasm32-unknown-unknown`, then run `make verify` for the
signed development checks.

[Specification](SPEC.md) · [Implementation map](docs/implementation.md) ·
[Progress](docs/progress.md) · [Verification](docs/verification.md) · [Contributing](AGENTS.md)
