# 197 · Functional selector lists

**Offline fixtures · 2026-12-23 · M6 · X1, R03, R05–R06, R08–R09, S03, V01–V04**

## Grammar and recovery

Use the existing [tokenizer](../../crates/engine/src/css/token.rs)
to isolate a balanced function, then tokenize its body once at that
level. Split on comma tokens. Nested functions, bracket groups and
quoted strings retain their own punctuation. An unclosed group can
consume the rest of the sheet. Balanced errors leave later rules intact.

Accept the unescaped ASCII case variants of `:is()`, `:where()` and
`:not()`. Require a complete [compound](../../crates/engine/src/css/selector/compound.rs)
in each argument. Child and descendant combinators remain available
outside the functions. Inside, reject combinators, relative selectors,
pseudo-elements, escapes and other unsupported syntax. Keeping only
a supported prefix could change both matches and specificity.

In positive `:is()` and `:where()`, drop the entire bad argument.
Empty and all-invalid lists match nothing. In `:not()`, reject the
function on any invalid argument, including empty slots. Apply this
strict rule even to forgiving lists below the negation. For example,
dropping `nav a` in `:not(:is(nav a,.skip))` could select a link that
the unsupported arm excluded. This deliberately rejects some nested
lists accepted by fuller implementations. An invalid `:not()` can itself
be discarded as a whole by an enclosing positive forgiving list.
A bad outer arm still rejects the rule.

This refines only the argument recovery in [ADR 187](187-attributes.md)
and [ADR 192](192-structural.md). Malformed attribute and child tests,
including invalid argument sizes or magnitudes, fail their compound.
The shared count limits below take precedence over recovery.

## Costs and limits

Keep the existing 16 attribute and 16 child predicate budgets per
outer arm. Charge each parsed test, even in a subsequently discarded
compound. Allow 32 argument slots in total across the arm, including
visited invalid and empty slots, ancestors and nested functions. This
allows two groups of sixteen alternatives without giving each group
fresh budgets. Allow four levels of list nesting to bound parse, match
and drop stacks. Limit each raw body, including comments and whitespace,
to 2,048 UTF-8 bytes before secondary tokenization, enough for short
lists with multiple attribute tests. Exceeding the list depth, body
or shared count limits rejects the whole rule. These are local fixture
limits. The initial balanced token scan and document budgets still apply.

Keep the [matcher](../../crates/engine/src/css/selector.rs) and
[cascade](009-styles.md) shared. Store alternatives once and compare
them with the same element and ancestor offset, stopping at the first
match. Expanding independent lists would multiply selectors. Reuse
preorder positions when any surviving nested test needs them. No
sibling search, per-element list allocation or retained style field.
Index only mandatory outer keys. A function alone can require checking
every element and attribute comparisons can still scan DOM strings.
This gives no new total work guarantee.

Compute the lexicographically greatest surviving argument specificity
at parse time for both `:is()` and `:not()`. Do not add a class for the
function itself. `:where()` contributes zero throughout its subtree.
Only matching outer selectors compete in the rule, as before. Rebuild
from attached elements after edits. Preserve all source restrictions.

Repeat the [local matrix](../../tests/compat/selector_lists.md) and
[controls](../verification/rendering.md#functional-selector-lists)
on changes. To roll back, remove the list predicate and parser together
and rebuild the guest. No dependency, protocol, script, permission,
public loading or release change.
