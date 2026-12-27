# 296 · Remove and toggle HTML attributes

**Offline workers · 2026-12-27 · M5 · J01–J03, R03, R05, S03, V01–V04**

Use the [existing DOM edits](208-dom-lists.md) for
[removeAttribute](https://dom.spec.whatwg.org/#dom-element-removeattribute)
and [toggleAttribute](https://dom.spec.whatwg.org/#dom-element-toggleattribute).
Initialization scripts can reveal a hidden element or adjust data
attributes without replacing the element or its listeners.

## Presence

Require a name and an element receiver. Convert the name to a string
once before inspecting the live store. A conversion can itself edit
the element. Remove a present attribute and return undefined. Leave
an absent attribute alone. For toggle, treat an omitted or undefined
force as inversion. Otherwise use its Boolean value. Return the final
presence. Insert an empty value on creation and preserve any existing
value when forced present.

Validate toggle names with the engine's restricted HTML name syntax,
even on a forced no-op. Use the existing ASCII case folding and
mutation errors. This is a subset of DOM name support. No namespace
API, new event attribute execution or resource discovery.

## Edits and rendering

Compute presence inside the native mutation. This adds a lookup on
changed values but prevents a page override of hasAttribute or
setAttribute from changing the result. Reuse the checked insertion
and removal paths. Deletion releases a slot without refunding prior
edit bytes. No-op calls must leave both the budget and dirty flag
unchanged. Selectors and dataset read the current store.

The original response policy still applies after a change. A revealed
element gets only the styles permitted by that policy. The existing
one-shot worker paints after the last startup turn. No wire, VM,
sandbox or browser launch setting changes.

See [checks](../verification/script.md#attribute-presence)
and [results](../progress.md#attribute-presence).

[ADR 298](298-reflected-attributes.md) exposes id and hidden through the same attribute store.
