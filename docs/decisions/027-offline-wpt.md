# 027 · Offline WPT color observations

**Adopted for isolated X1 evidence · 2026-12-21 · [V02](../../SPEC.md#verification)**

## Decision

Keep a [small selection](../../tests/wpt/README.md) of upstream files at
one reviewed revision with its license and hashes. Extract literal data
only. Exercise the public parser and [computed style pass](009-styles.md)
against a fresh synthetic document for each row. Keep the upstream expected
values independent of the engine. Pin known mismatches to the observed
result as well as the specific input. Any change requires review.

## Alternatives and consequences

Running the upstream harness requires scripting and CSSOM support outside
this slice. A hand-copied list of colors would lose the link between each
assertion and its source. Reading selected rows directly adds a small amount
of format-specific code that must be reviewed when updating the pin.

A green Cargo test confirms the measured baseline. Known failures still count
against feature acceptance. Invalid declaration fallback can show an incorrect
override but cannot establish the CSSOM rejection behavior. Report these
observations separately from full WPT runs and keep public gates unchanged.

[ADR 125](125-modern-rgb.md) extends the selection with RGB validity
and computed rows, a declaration count and a second prior color.
