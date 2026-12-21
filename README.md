# Browser Engine

A macOS browser with two ways to open a page. The goal is to use the browser
for everyday work while building an independent rendering engine in Rust.

**Design stage** · [Specification](SPEC.md) · [Progress](docs/progress.md) · [Decisions](docs/decisions/README.md)

There is no executable yet. The repository currently contains the design, acceptance
criteria and contribution rules.

## One window, two engines

**WebKit** is the planned default for everyday browsing. The application owns
the tabs, address bar, shortcuts, history and session recovery.

**The Rust engine** will turn HTML and CSS into pixels. Its first target is a
small offline website where you can read a page, resize the window, follow a
link and go back. Later milestones cover styles, images and JavaScript.

The active engine will be visible in each tab. Switching engines will open a
fresh page with separate site data. An unsupported page will never silently
send a second request through another engine.

## Where to start

| If you want to… | Read |
| --- | --- |
| Understand the scope and milestones | [SPEC.md](SPEC.md#milestones) |
| See what has actually been completed | [Progress log](docs/progress.md) |
| Understand the engineering tradeoffs | [Design decisions](docs/decisions/README.md) |
| Check how a feature will be evaluated | [Verification guide](docs/verification.md) |
| Make a change | [AGENTS.md](AGENTS.md) and the [documentation workflow](docs/README.md) |

The specification is the source of truth. Every project change must update it
and the progress log together. Implementation is awaiting a separate go-ahead.
