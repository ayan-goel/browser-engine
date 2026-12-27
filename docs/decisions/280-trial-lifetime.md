# 280 · Trial evidence lifetime

**Offline verification · 2026-12-27 · M4 · F03, S03–S04, V01–V04**

Apply the [reviewed lifetime rules](258-first-load-answers.md) at the
[readiness lock](../../crates/platform-macos/LivePath/ready.py). A digest
can stay identical after the material it identifies expires. The broker
already rechecks time at use. A build or a long pause for approval can
consume the remaining window before it reaches that check.

## Checks

Keep the original source, page, certificate, folder, permission and
digest checks first. Bound each private read to the publisher limit
plus one byte to detect excess. Retain these same checked bytes for
the duration of the call. Match the Apple digest and both version
numbers to the current review and enforce the compiled floors.

Use the same offline issuer checker as staging for each pinned CRL.
Require the signed issue and expiry times, digest and number to agree
with the accepted scope and floor. Check dates both at entry to the
signature checks and on return, refusing a clock regression. The
earliest of the two signed expiries, either 24-hour fetch limit or the
seven-day log list limit ends the window. Expiry is exclusive.

After a person confirms the build and the signature check repeats,
require at least 900 seconds left. This repeats the runbook threshold
before the one-use mark. It cannot authorize a build or substitute
for the approval, manual clock comparison or broker checks.

## Limits

Rechecking costs two local issuer verifications on each call. It adds
no publisher request, no stored data and no alternate executable or
trust source. It cannot detect every clock error or authenticate a
different physical machine. The empty bundle and all existing stop
conditions remain in place.

See [verification](../verification/shell.md#trial-app-checks) and
[results](../progress.md#trial-evidence-lifetime).
