# 273 · Inline script document checks

**Offline checks · 2026-12-27 · M5 · J01–J03, R01–R03, S01–S04, V01–V04**

Continue the [response policy](272-inline-script-policy.md). The new
[worker input check](../../crates/script/src/public/document.rs) is linked
only into offline tests. It requires a candidate decision and the two
known style restriction bits. Neither a valid document nor a permissive
style mask can replace the response check. No VM runs in these tests.

## Source and tree

Require strict UTF-8 without NUL within the public 64 KiB HTML limit.
Use the ordinary BOM and line ending normalization. A bounded token
walk sees explicit start and end tags before tree repair can discard
them. The [reader tokenizer](../../crates/engine/src/html/token.rs)
can finish an incomplete tag as EOF. Require a clean end of input for
this path. Reject any base, meta http-equiv, conflicting meta charset
or attribute name starting with on, even late in the document.

Limit the subset to HTML without templates, noscript, plaintext,
foreign content, embedded objects or frames. These need additional
parsing or execution contexts. Accept a bare script start tag or one
type attribute for empty, text/javascript or application/javascript.
No src, module, nonce, event attribute, extra attribute, self-closing
syntax, escaped script state or incomplete end tag. A single unsupported
case rejects the batch. Scripts in comments, textareas, titles, style
text and ordinary quoted attributes do not supply tasks.

Require at least one nonblank source. Allow 16 elements to bound
independent task starts, 16 KiB per normalized source and 32 KiB
combined to keep a source snapshot within half the document budget.
Check the [parsed tree](../../crates/engine/src/html/token/inline.rs)
for exactly the same reachable HTML script texts in order. The list
never grows from a later DOM edit. The ordinary parser and the picked
file worker retain their existing behavior.

## Tradeoffs and gates

A DOM walk alone lacks original tag spelling and explicit end tags.
The additional token pass costs one bounded scan and copies source
text. Both passes use the same tokenizer. Agreement does not establish
full HTML script parsing compatibility. Ordinary pages with mixed
script types or additional attributes can fail this conservative check.

The policy and bytes still need binding across a versioned process
boundary. Require a verified worker before transferring the document,
keep style restrictions through every render and reject stale replies.
The worker, static trial protocol and public loading switch are unchanged.
No new authority, file access, fetch, dependency or persistence.

See [tests](../verification/script.md#inline-script-documents) and
[results](../progress.md#inline-script-document-checks).

[ADR 274](274-script-handoff.md) checks one opening in memory. Authentication of real process endpoints remains open.
