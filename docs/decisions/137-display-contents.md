# 137 · Boxless normal flow

**Offline fixtures · 2026-12-22 · M6 · X1, R04–R09, S03, V01–V02**

## Computed display

[CSS Display 3 §2.5](https://www.w3.org/TR/css-display-3/#box-generation)
removes the element's boxes while preserving its children and text.
Accept one ASCII case-insensitive identifier, including the escapes
supported for [flow](118-display-flow.md). A second token invalidates
the declaration. Expose `Display::Contents` as a distinct computed
value. An inline alias would allow the wrapper's padding, background,
borders and line height to change geometry even with no text.

Keep hidden and source suppression ahead of author choices. After
resolving the cascade, including explicit inheritance, [the document
element](https://www.w3.org/TR/css-display-3/#root) computes contents
to block. Follow the [non-normative HTML list](https://www.w3.org/TR/css-display-3/#unbox-html)
by computing it to none on br, wbr, meter, progress, canvas, embed,
object, audio, iframe, img, video, frame, frameset, input, textarea
and select. This suppresses even fallback text and prevents a direct
image request through fixture [discovery](../../crates/protocol/src/render/discover.rs).
Treat svg and math tags with this value as suppressed foreign roots.
The HTML tree has no namespace model. No general SVG, MathML, native
control, generated content, table or list marker behavior is implied.

## Layout and targets

Keep computed properties on the element for inheritance, including
explicit inheritance of non-inherited properties. The normal-flow
traversal passes the current style and link to child visits in document
order without changing the containing block, splitting a line or
suspending outer inline edges. Track wrapping overrides even without
a fragment so a following image uses the correct common ancestor.
A wrapper's own width cannot supply a percentage basis. Under the
[existing query contract](115-line-sign.md), a declared inline-size
container without a block box still makes the query width unavailable.

Flattening the DOM would change child selectors and inherited values.
A second tree would require more storage and another mapping for
interactive descendants. The existing traversal still visits wrappers
and can retain a wrap restoration per nesting level. Text may coalesce
across omitted edges. Existing font, nesting, fuel and paint limits
still apply. No new resource authority or fallback path.

Use the [CSSOM View box requirement](https://www.w3.org/TR/cssom-view-1/#dom-element-scrollintoview)
as the fixture convention for fragment coordinates. Omit boxless IDs
from the scene. Retain the first participating box for a given ID and
the ordinary wrapped coordinates on descendants. Links own their
visible text and descendant items only. Empty links disappear in the
existing focus pass. This does not implement DOM fragment navigation,
CSSOM, accessibility APIs or event dispatch.

## Evidence and rollback

Keep [ADR 116](116-display-vectors.md) controls and all 275 selected
calls. Only valid line 43 and computed line 46 change classification.
The ten [alias observations](118-display-flow.md) and four scripted
skips stay separate. Compare [authored geometry and pixels](../verification/rendering.md#offline-display-vectors)
and [guest discovery and hits](../../crates/isolator/tests/page_style.rs)
independently. Check cancellation on the final combined guest because
a rebuilt module can shift the [paint checkpoint](071-paint-checkpoint.md).

Rollback removes the variant, adjustment and traversal changes together,
restores the two known failures and removes the new fixture expectations.
Rebuild the guest and recheck both partial surfaces. No persistent data,
dependency, permission, UI or gate change.
