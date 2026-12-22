# 123 · White-space aliases

**2026-12-22 · M6 · X1, R05–R06, V01–V02**

[CSS Text 4](https://www.w3.org/TR/css-text-4/#propdef-white-space)
sets omitted components to their initial values. Collapse with wrapping
maps to `normal`. Accept `collapse`, `wrap`, `collapse wrap` and
`wrap collapse`. Preserved whitespace without wrapping maps to `pre`.
Accept `preserve nowrap` and `nowrap preserve`.

Use the [existing preformatted flag](../../crates/engine/src/css/typography.rs)
only for complete equivalents. The two components vary independently
elsewhere. In particular, bare `preserve` wraps, and bare `nowrap`
collapses whitespace. Mapping either to `pre` would produce the wrong
line breaks. Leave unsupported or duplicate combinations unparsed so the
cascade retains its prior value. Keep keyword escapes local to this
grammar and leave property names, selectors and other properties alone.

This does not add longhand support, trimming, CSSOM, general segment
break transformations or additional modes. Keep all [ADR 122](122-white-space-vectors.md)
cases. The [layout comparison](../../crates/engine/src/styled/tests.rs)
checks both line breaking and exact output against both existing modes.
A rollback must restore the six rejected calls and their diagnostics
together with the parser. No data migration, grant or gate changes.

[ADR 124](124-nowrap.md) replaces the Boolean with a three-mode value
and extends the same 72 calls to a third prior state for `nowrap`.
