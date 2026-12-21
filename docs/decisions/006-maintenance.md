# 006 · Keep design, evidence and code together

**Workflow accepted by owner instruction · Size limits proposed · 2026-12-21 · [Development](../../SPEC.md#development)**

## Context

The owner requires a single source of truth, a history of progress and choices,
readable modules and selective comments. A long-running engine project can
otherwise accumulate outdated plans and unexplained exceptions.

## Decision

Keep current requirements in SPEC.md. Update it and the progress log in every
change set. Capture lasting choices in numbered records and small local choices
in the log. Preserve previous decisions when replacing them. Keep the README
short and point to the authoritative detail.

The initial working convention targets fewer than 200 lines per handwritten
source or test file, starts splitting at 250 and caps files at 300. Explain
invariants, tradeoffs and failures close to the logic. See [AGENTS.md](../../AGENTS.md)
for the operative rules.

## Alternatives

Commit history alone rarely records rejected alternatives or unrun checks.
Copying the specification into each guide creates conflicting versions.
A rigid function-count rule would ignore differences in algorithm complexity.

## Consequences and review

Every change has a small documentation cost. Group related edits and keep log
entries specific. Revisit the proposed file limits if they repeatedly separate
a single cohesive algorithm. Document any replacement convention before using it.
