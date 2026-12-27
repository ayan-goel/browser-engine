# 283 · Live document roots

**Offline study · 2026-12-27 · M5 · J01–J03, R03, R05, S03, V01–V04**

Extend the [one-shot readiness setup](282-document-ready.md) with
read-only documentElement, head and body getters for HTML pages.
A startup listener can now find the page's own elements without an ID.

## Lookup and ownership

Start at the current document root. Select its direct HTML element,
then the first matching direct head or body child. Return null when
absent. Resolve the current parentage each time. A shortcut through
querySelector could return a nested element of the same name. Caching
a wrapper as the answer would retain an earlier body after replacement.

The existing [element registry](../../crates/script/src/dom.rs)
gives each live or detached element a stable wrapper in one VM.
Reattaching an element restores that same wrapper as the answer.
Lookup scans only direct children. Repeated reads pay for those scans
within the existing document and task limits.

## Scope

The worker parses the full document before the first script. The
properties describe that tree even while readyState reports loading.
No setter, frameset support, parser-time execution or implicit creation
on a missing read. Dynamic styles remain subject to the original
response restrictions. Adding a script element never adds to the
checked source snapshot. No new globals, grants, loader or wire data.

See [checks](../verification/script.md#live-document-roots) and
[results](../progress.md#live-document-roots).
