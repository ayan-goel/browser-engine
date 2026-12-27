# 208 · Scoped DOM lists and element edits

**Compiled fixtures only · 2026-12-23 · M5 · J01–J02, R03, R05, R08, S03**

Extend the [compiled worker](023-script.md) under the same VM limits and
watchdog. The [dom-lists case](../../crates/script/src/dom/lists.rs)
has a fixed name and silent exit. It accepts no page, source, selector,
session action or URL at runtime. The reader, permissions and public
scripting gate stay unchanged.

## Selector boundary

This replaces the lookup limits of [ADR 080](080-offline-page.md) and
[ADR 084](084-mdn-delegation.md). Accept one unescaped ASCII CSS
identifier as a tag, ID or class, or one [HTML attribute test](187-attributes.md).
Keep both MDN fixtures and both drivers unchanged. In particular,
`input#fname` and `#container.tile` still throw SyntaxError.

The [simple selector](../../crates/engine/src/css/selector.rs) restricts
the token shape before using the cascade's compound parser and matcher.
Allow 514 UTF-8 bytes including outer whitespace so an entire 512-byte
attribute body fits with brackets. Reject the comment opener anywhere,
even inside a quoted value. The stylesheet scanner could otherwise discard
an unterminated suffix. Reject lists, compounds, combinators, universal
selectors and pseudo-classes in full. This keeps HTML case comparisons
and class token boundaries consistent without another CSS implementation.

Use the [existing preorder walk](../../crates/script/src/dom/elements.rs)
below the receiver, skipping the receiver itself. A document sees only
attached descendants. An element can also search a detached subtree.
Stop at the first match for querySelector. For querySelectorAll, materialize
the current wrapper sequence once. A frozen array with item, indexing,
length, iteration and forEach keeps membership fixed while the elements
remain mutable. This costs a scan and storage proportional to the matches.
There is no NodeList prototype or live index.

## Data attributes and moves

Use the built-in QuickJS Proxy intrinsic only in the compiled page VM.
The [binding](../../crates/script/src/dom/dataset.js) captures and removes
its constructor before page source runs. Other VMs retain their existing
intrinsics. Accessors for the keys present at creation would miss new
attributes and could not intercept deletion. Instead, keep one proxy
per wrapper and consult native attributes for each operation. A null
prototype and rejection of descriptor definitions prevent shadow values.
Enumeration follows the engine's sorted attribute map. This adds lookup
and wrapper costs. It grants no I/O or module loading.

Map ASCII capitals to hyphen plus lowercase and invert that mapping for
keys. A hyphen followed by an ASCII lowercase letter cannot round-trip,
so a write throws SyntaxError. Use the existing checked HTML names and
cumulative ledger. Report invalid names as InvalidCharacterError and
quota refusals as TypeError. A missing key reads as undefined. Deleting
an absent attribute leaves rendering clean. Deletion never refunds bytes.

Resolve every argument to a wrapper in this VM before entering the
[mutation](../../crates/engine/src/html/dom/mutation.rs). Sequential
appendChild calls could leave a moved prefix after a depth or cycle
error. Preflight the final trees as a batch, counting a selected nested
child at its own destination. Detach once per selected node, scanning
each former parent's children once. Attach in last-occurrence order.
The temporary sets cost space proportional to distinct arguments and
former parents. No string children, fragments or cross-document adoption.
Use named errors for the fixture checks without a DOMException hierarchy.

Run the [focused checks](../verification/script.md#scoped-dom-lists)
after changes. Reverting the binding requires removing the case and the
page-only intrinsic together. No new document input or worker lifetime.

[ADR 284](284-element-ancestors.md) uses the same simple selector rules for live ancestry, independently of event paths.

[ADR 296](296-attribute-presence.md) shares the attribute store with removeAttribute and toggleAttribute.
