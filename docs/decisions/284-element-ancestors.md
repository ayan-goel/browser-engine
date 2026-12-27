# 284 · Element matching and closest

**Offline workers · 2026-12-27 · M5 · J01–J03, R03, R05, S03, V01–V04**

Extend the [simple DOM selectors](208-dom-lists.md) with the
[Element matching operations](https://dom.spec.whatwg.org/#dom-element-closest).
An event can originate on a child of the relevant control. Finding the
nearest matching owner must also work while that control is detached.

## Lookup

Use the same bounded grammar, syntax errors and matcher as querySelector.
Test the receiver itself for matches. Begin closest with that same test
and follow current element parents until a match or the end of the chain.
Return the existing wrapper or null. Never fall back to a search of the
attached document.

The [event path](204-dom-actions.md) is a snapshot. Moving an element
during a callback does not reroute the event, but changes the result of
a subsequent closest call. Follow native parent handles so page-defined
getters cannot supply an unrelated path. Convert the selector before
borrowing the tree. Parse once per call and register only the winner.
Walking a full document list instead would visit unrelated nodes and
miss detached roots. The existing tree depth and task limits apply.

## Scope

Keep the existing 514-byte single selector subset. No selector lists,
compound selectors, combinators or pseudo-classes. No new global object,
event source, document input, network access or persistence. Existing
workers share the binding. Public execution remains disabled.

See [checks](../verification/script.md#element-matching-and-closest)
and [results](../progress.md#element-matching-and-closest).

[ADR 285](285-document-delegation.md) includes the one-shot document on the original event path of connected elements.

[ADR 299](299-tree-membership.md) distinguishes live tree membership from the saved path during dispatch.
