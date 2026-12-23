# 080 · One compiled MDN page

**Test only · 2026-12-22 · M5, J01–J02, R03, S04**

Extend [ADR 023](023-script.md) for one reviewed teaching example. Keep
the case driver project-authored. Compile the complete upstream HTML
directly into the development worker. Neither the reader nor the worker
may load an external page or choose source bytes at runtime. The signed
probe and budget checks still precede the case. The portable suite uses
the same fixed inputs and supervisor without a macOS sandbox.

[ADR 084](084-mdn-delegation.md) adds a second reviewed example and ID lookup.

## Source review

The MDN Learning Area contributors published
[Prevent default example](https://github.com/mdn/learning-area/blob/21973263ba859ff3477919087b488157f9d618a6/javascript/building-blocks/preventdefault/index.html)
under [CC0 1.0 Universal](https://github.com/mdn/learning-area/blob/21973263ba859ff3477919087b488157f9d618a6/LICENSE).
The [page](../../crates/script/fixtures/mdn/index.html) and
[license](../../crates/script/fixtures/mdn/LICENSE) match revision
`21973263ba859ff3477919087b488157f9d618a6` byte for byte.
Check both [SHA-256 pins](../../crates/script/fixtures/SHA256SUMS)
before use. An update needs a fresh source and license review, new pins
and a rerun of both [worker suites](../verification/script.md#mdn-prevent-default).

- Lines 1–13 set metadata and a local bottom margin on divs.
- Lines 14–27 contain two empty text inputs, a submit control and an
  empty paragraph. The form has no action or named fields.
- Lines 28–40 find the form, fields and paragraph and install a submit
  listener. If either value is empty it cancels and writes a fixed message.
  Lines 41–42 close the page. No external resources or asynchronous work.

## Scope and cost

Rewriting the lookups would test our own adaptation. Instead, implement
only first-match document lookup for one tag made of ASCII letters.
Reject unsupported syntax before traversal. The tree walk costs up to
one document scan per query. This grants no general CSS selector support.
Use synthetic event dispatch for the non-cancelling control so a valid
form cannot initiate navigation or submission. Compare against authored,
script-free HTML in the same painter. This can catch missed mutations
and stale frames but cannot establish independent renderer accuracy.

[ADR 208](208-dom-lists.md) supersedes the selector limit for compiled
fixtures. The original driver and pinned page remain unchanged.
