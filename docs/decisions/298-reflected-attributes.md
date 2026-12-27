# 298 · Reflect ID and hidden state through HTML attributes

**Offline workers · 2026-12-27 · M5 · J01–J03, R03, R05, S03, V01–V04**

Use the [same store](296-attribute-presence.md) for property writes,
attribute methods, selector matches and style resolution. Independent
JavaScript properties would let an element report a new ID or visibility
while lookup and paint still used its previous attributes.

## Identity

Read the current id attribute or return an empty string on absence.
Convert a new value once and store it through the existing checked edit.
An empty attribute still matches an attribute presence test but does
not assign an [ID](https://dom.spec.whatwg.org/#concept-id). An empty
getElementById lookup previously returned an element with an empty
attribute. Return null for that lookup. For duplicate IDs retain the
first match in current document order. A detached wrapper keeps its
own ID while document lookup excludes it.

## Visibility

For [hidden](https://html.spec.whatwg.org/multipage/interaction.html#the-hidden-attribute)
return false on absence, the canonical string until-found for that
case-insensitive keyword and true for other present values, including
the literal text false. For the supported primitive setters remove
the attribute on a falsy value, retain the normalized keyword for
until-found and write an empty attribute for other truthy values.

The existing renderer suppresses any hidden element. It has no
automatic reveal on a search hit or fragment and no beforematch
event. This is a limited reflection of the HTML state. Do not use
the keyword to expand the search or navigation contract.

## Bounds

Read live values on every access instead of maintaining a second
index or cache. Nonempty ID lookup retains the existing tree walk.
Use the same attribute count and cumulative byte budget for every
property edit. A refused write leaves the old value. Preserve both
style restrictions when a revealed element becomes visible. No
new worker mode, grant or public script path.

See [tests](../verification/script.md#reflected-id-and-visibility)
and [results](../progress.md#reflected-id-and-visibility).
