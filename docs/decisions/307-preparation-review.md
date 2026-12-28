# 307 · Review before preparing one private candidate

**2026-12-28 · M4 · A03, F03, S01–S04, V01–V04**

[ADR 301](301-trial-signing-consent.md) permits preparation after the
other checks and reserves the launch decision for the owner. This
review records the evidence needed to move from the empty public
source to one private candidate. No other load or data refresh.

## Before step 9

- Steps 1–8 ran under the [one M01 retry](302-m01-scope.md). The exact
  receipt starts at 2026-12-28 05:14:36 UTC. Keep the first expiry
  at 2026-12-29 05:14:36 UTC or earlier on any signed limit.
  Use the named Mac, page and original evidence only. Require at least
  two hours left at preparation. Never extend the clock or reuse a waiver.
- [Trust comparison](../self-audit.md#december-28-offline-review) and
  [saved path](304-ct-state-revisions.md) reconcile the new denials,
  scoped status, CT and the verified leaf. Reject other material.
- [M2](../gates.md#m2--shell-and-privacy) is scoped to fixtures.
  [ADR 306](306-signed-restart.md) adds same-identity recovery to
  the existing loading and idle loss tests. Keep M3's controlled scope.
  [The review](../self-audit.md#static-trial-preparation-review) covers
  the two paint controls, worker limits, denial, cancellation, clean
  release, failure, privacy, toolchain and static recipe.
- Require the complete Linux and Mac runs on this exact review tree,
  including the added four launches, a matching five-role signed offline
  inventory and a clean merge. A pending run or different tree is a stop.

## Test workspace correction

The [private offline run](../progress.md#trust-fixture-layout) stopped
during compilation because a temporary workspace lacked the historical
root at its source path. Keep that failed result. The correction changes
only the two test workspaces and their shared historical exporter.
Require both complete suites on the corrected base and a new clean
private revision with the same reviewed material. Repeat every
offline stage on that revision before signing. Do not repeat the
download or create another evidence set.

## Before signing and opening

The production recipe cannot be used as a rehearsal. It selects the
outbound grant. Check the recipe, synthetic positive and refusal cases,
the empty-source refusal and the no-grant variants before preparation.
Do not run the network version to collect those results.

After the above checks, follow [steps 9–10](../trial-day.md#the-single-load)
privately. Compare all changes against the reviewed tree. Only the
reviewed constant, corresponding positive and refusal checks, and
local evidence notes may change. Keep the private source, artifacts
and signed inventory off the remote. Repeat the offline checks on
that exact source before signing. Verify the full signing digest,
five programs, direct imports, guest, grants, pairing and dates on
the actual package without launching it. No diagnostic host can
substitute for this inspection.

A signed artifact has network capability through its broker, even
while unopened. Keep it local. Stop before launch for [step 11](../trial-day.md#the-single-load).
Keep the personal terminal check, 15-minute minimum, single-use
marker and retirement. Never test the opening command on the
prepared artifact. A rebuild requires a new decision. Live network
behavior, B6 and M4 remain unverified.

See [progress](../progress.md#signed-restart-checks).

[ADR 309](309-trial-operator.md) records the December 28 operator rule and retirement of the first attempt.
