# 300 · Ordered replacement in the live class list

**Offline workers · 2026-12-27 · M5 · J01–J03, R03, R05, S03, V01–V04**

Extend [live class edits](204-dom-actions.md) with the
[DOMTokenList replacement](https://dom.spec.whatwg.org/#dom-domtokenlist-replace)
and indexed item methods. Keep one list per element wrapper and no
second mutable store.

## Reading the list

Read the native class directly through the wrapper index. This keeps
the list live after an attribute edit even when script overrides the
element's className or attribute methods. The value property and
string conversion reflect the original spacing and duplicates. Setting
value writes the supplied string through the checked attribute binding.

For length and item, split on the five HTML spaces and keep each token
at its first position. Convert the index to an unsigned 32-bit integer
before reading. Return null outside the list. Each access scans the
current attribute. This costs more for repeated reads but avoids
invalidation on direct edits, detach or replacement.

## Replacing a token

Require both arguments. Convert both before validation or inspecting
the class. Empty strings take precedence over whitespace errors.
On a missing token return false without creating or normalizing the
attribute. Otherwise walk the old tokens in order, inserting the new
token at the old token's position. An ordered set keeps the earlier
occurrence if both already exist.

Serialize once. Charge a changed result through one checked write.
Separate remove and add operations could lose the old class on a
refusal or move a token to the end. The old attribute and dirty flag
survive a rejected replacement. No changes to the response style
policy, worker isolation or public activation. Indexed properties and
general iteration remain outside this subset.

See [checks](../verification/script.md#live-class-replacement) and
[progress](../progress.md#live-class-replacement).
