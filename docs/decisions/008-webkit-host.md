# 008 · Local sandboxed WebKit app

**Adopted for M2 development · 2026-12-21 · [M2 contract](../../SPEC.md#m2-implementation-contract)**

## Decision

Keep the offline reader independently linkable. The WebKit target links the
same reader views and opens them in a separate window through File. Keep WebKit
navigation, website data, focus and file selection on the native side so
there is no JavaScript-to-Rust privilege bridge. The host assigns a tab owner
and retires stale native navigation tokens before accepting later callbacks.

Use separate local application identifiers for the development build and
the test runner. Sign each bundle locally with App Sandbox, outbound client
network and user-selected file access. No broad filesystem entitlement or
transport exception is required. A test must fail if the synthetic outside
sentinel is missing or readable. See Apple's [sandbox guide](https://developer.apple.com/documentation/security/app-sandbox).

Normal windows share the normal store. All windows of one private session use
the same nonpersistent store, discarded at final private close. Separate
application records use SQLite. A clear invalidates pending snapshot saves.
Keep search off until a provider is chosen, and restore opt-in. Recent transfer
UI is memory-only for now. Stage downloads in a unique app-owned directory,
then move them to a new, confirmed destination. This avoids partially replacing
a user's existing file. A collision fails and requires a new destination.

## Costs and alternatives

A single standalone executable would simplify compilation but would require
WebKit in the offline reference build. Testing in the main app container would
risk altering a real profile. A local signature works for development, but
rebuilds can change the code identity. Distribution requires independent review
and a different signing process. Confirm behavior using the final signed build
before making claims about real profiles, file panels or crash isolation.
