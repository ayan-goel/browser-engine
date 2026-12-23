# 202 · Reader media widths

**Offline fixtures · 2026-12-23 · M6 · X1, B04–B05, N01–N02, R05–R09, S03**

## One width for styles and layout

Use [the viewport](../../crates/browser/src/reader/viewport.rs) in CSS
pixels, including fractional values after zoom. The [preparation job](../../crates/browser/src/reader/navigation/prepare.rs)
passes its captured width to the cascade and layout. Keep the [compiled
sheet lookup](009-styles.md) and default inline policy. The immutable DOM
and sheets let the reader retain the cascade's width dependency flag even
when no conditional rule currently matches.

Extend [046](046-reader-navigation.md) and [051](051-native-navigation.md).
Check the ticket before any work on delivery. If the width changed, use
the pending page's sheet lookup and the current width before resolving
anchors or restoring scroll. Apply the same reflow to a displayed page
with its own lookup. Recompute a dependent map on each width change.
Tracking individual breakpoints could save work but would duplicate
the engine's matching rules. Height-only changes and scrolling keep the
scene. The plain path skips CSS and ordinary styled pages keep their map.

## Prepared resources and input

A hidden subtree can become visible during delivery or a later resize.
For dependent documents only, prepare all referenced [bundled images](../../crates/browser/src/site.rs)
in the existing job. This can decode a picture that remains hidden.
The cost is limited to three compiled resources, deduplicated by bytes
under the same [document budget](010-image-decoding.md). Deferring that
work to resize would move decoding onto the main thread. Keep the same
indices throughout the document. Layout still suppresses hidden subtrees.
A missing or refused picture uses the existing fallback. This rule applies
only to trusted in-process fixtures and never authorizes a resource request.

[Styled layout](../../crates/engine/src/styled/links.rs) compacts links
after removing invisible fragments. Equal link counts can hide a change
of destination at the focused index. Clear focus if the ordered targets
differ. This may drop focus on an unchanged link when a neighbor disappears,
but avoids guessing which duplicate URL to refocus. A fresh click uses
the current scene. No change to navigation authority or shell controls.

See the [reader checks](../verification/rendering.md#reader-media-widths).
No new document input, fixture bytes, permissions or gate changes.
