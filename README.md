# Browser Engine

A browser built from scratch in Rust for Apple Silicon Macs. The current
offline build reads two bundled pages. Follow a link, resize the window, zoom
and go back to see the document reflow and your scroll position return.

Use macOS 14 or later, Apple Command Line Tools and Rust 1.88 or newer.

```sh
make browser
open target/Browser.app
```

Tab focuses a link and Return opens it. Use ⌘[ and ⌘] for history, ⌘R to
reload and ⌘+, ⌘− or ⌘0 for zoom. Public browsing and scripts are disabled.

Run `make check` for portable tests or `make verify` on a logged-in Mac for
the full suite. The app is locally signed for development.

[Roadmap](SPEC.md#milestones) · [Build policy](docs/decisions/013-one-engine.md) ·
[Progress](docs/progress.md) · [Contributing](AGENTS.md)
