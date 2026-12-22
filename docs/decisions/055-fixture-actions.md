# 055 · Offscreen action controls

**Test only · 2026-12-22 · M2 · B11–B12, D01, S01 · Extends [033](033-offline-actions.md)**

The [Mac check](../../tests/macos/host.mk) compiles a separate static
adapter against the ordinary browser rlib. The standalone executable links
it and the AppKit controls. [ADR 075](075-actions-shell.md) adds a
second test executable with reader controls. A browser feature or host
command-line switch could put synthetic gestures in a product build.
Keeping them outside both targets costs a separate compile. The original
standalone test leaves shell routing and input provenance unverified.

One synchronous callback borrows a Rust owner on the main thread. No
pointer survives the callback. The [driver](../../tests/macos/actions/workflow.rs)
registers the same fragment-bearing fixture in both modes. Selection
and user gestures are explicit test inputs. Rust supplies the prompt
origin, mode and capability, checks every decision and consumes the
grant. Only fixed choices and chunks exist. Swift gets copied fields
and byte counts. The only images written are test captures.

Bind a button to its prompt when creating it. Keep the current and one
displaced prompt so a late click reaches the Rust identity check even
after a retry. Reject older IDs locally. Looking up the latest prompt at
click time would let an old approval authorize a new request. Serial
numbers are local routing keys with no authority outside this executable.
