# 187 · HTML attribute selectors

**Offline fixtures · 2026-12-23 · M6 · X1, R05–R06, R08–R09, S03, V01–V02**

## Decision

Extend the [fixture cascade](009-styles.md) with a subset of Selectors
Level 4 §6. Reuse the CSS tokenizer's balanced group scan. A closed
square group carries its raw body as one token, so strings and comments
cannot leak commas into the selector list or braces into rule recovery.
Only the [attribute parser](../../crates/engine/src/css/selector/attribute.rs)
interprets that body. Keep bracket groups invalid in custom properties.
Splitting the original text at a comma or closing bracket would break
quoted values. A second matching pass would bypass specificity and
duplicate ancestor traversal.

Use an unescaped identifier for the name, an identifier or quoted
string for a value, and optionally one ASCII case-insensitive flag
letter after a value. Match the first DOM attribute of that name, with
HTML references already decoded. Fold ASCII in names once per test.
Use the HTML legacy insensitive list in the matcher for unflagged values.
Other values, including class, ARIA, data and href, compare exactly.
Override with `i` for ASCII folding or `s` for exact comparison. Treat
empty strings as present. Equality can match an empty value. A word
must equal one complete nonempty ASCII whitespace token. A dash match
requires equality or the value followed immediately by a hyphen.
Empty prefixes and suffixes never match. Leave namespaces, escapes,
NUL, substring search and live form state outside the subset.

Count every occurrence like a class. Extend the [candidate index](094-page-packets.md#renderer-capacity)
with the first required attribute name when the subject has no ID,
class or tag. This costs an extra map and owned keys but avoids sending
all attribute-only rules to every element. Always recheck all predicates
and take the maximum matching specificity in the existing rule order.
Keep inline policy on declarations. Presence checks still see DOM
attributes. Selector strings never become resource names.

## Work and recovery

Charge at most 16 tests per selector arm across all compounds, including
repeats. Limit each raw bracket body to 512 UTF-8 bytes including spaces
and comments before retokenizing it. These fixture limits cover compound
state and short references while bounding extra temporary tokens and
comparisons. Exceeding either rejects the list, including otherwise valid
arms. Balanced invalid groups leave later rules available. An unclosed
group can consume the rest of its sheet.

The outer sheet scan, element count, depth and guest budgets still apply.
A word test can scan a complete HTML value per candidate. Borrow its
tokens without collecting them or folding a copy. Exact, prefix, suffix
and dash tests need at most the bounded comparison length plus a delimiter.
Defer arbitrary substring searches to avoid repeated overlapping scans.
This gives no new document-wide work guarantee.

The [local matrix](../../tests/compat/attributes.md) is independent of
the pinned WPT controls. [Reproduction](../verification/rendering.md#html-attribute-selectors)
includes source masks, cancellation and allocation checks. Revert the
token, matcher and index together to restore unsupported brackets.
No DOM, wire, scripting, permission or public access change.

[ADR 197](197-selector-lists.md) extends compound matching. It refines
invalid argument recovery inside positive forgiving lists and shares
the existing per-arm test count across nested alternatives.
