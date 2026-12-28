# 278 · Full trial signing identity

**Offline verification · 2026-12-27 · M4 · A03, S01–S04, V01–V04**

The [approval request](../trial-day.md#the-single-load) calls for
SHA-256. The original [locked recipe](244-live-path-app.md#the-locked-recipe)
reported the 40 hexadecimal characters of CDHash. That is the signing
identifier used for child pins. It does not give a person the full
SHA-256 value of the app's CodeDirectory.

## Check

Read the app signature's active hash type, CDHash and full SHA-256
candidate. Require exactly one of each, a 32-byte SHA-256 digest in
lowercase hexadecimal and the active CDHash equal to the first 40
characters. Any absent or ambiguous evidence stops the check. Keep the
existing four nested code pins, build identity, full entitlement checks
and signature verification.

Use the full 64-character value at packaging, in the approval request
and at the terminal. A digest of the main executable file alone would
identify a different object from the CodeDirectory that macOS verifies.
The digest identifies the app's signed code directory. It is not a
separate checksum of a compressed archive or an arbitrary folder tree.

The person at the terminal still checks the full page, commit and digest
against the approval and types the same confirmation and prefix. Repeat
the readiness check, deep signature verification and five-role inspection
after that pause. Require exact agreement with the pre-prompt report
before marking the folder used. These additional checks cost a second
inspection and do not establish an atomic launch or prove consent.

## Scope

Use the same digest check on offline builds so the system signing
tool's output is tested before any network grant. No change to batch
timing, preflight, access, approval, freshness or retirement. The
evidence bundle stays empty. The runbook still stops before step 9.

See [offline checks](../verification/shell.md#trial-app-checks) and
[results](../progress.md#trial-signing-identity).

[ADR 279](279-trial-inventory.md) extends the inventory to the signed sockets variant and distinguishes it from the final trial.

[ADR 280](280-trial-lifetime.md) repeats the existing expiry rules at readiness and after manual confirmation.

[ADR 301](301-trial-signing-consent.md) records conditional permission to prepare and sign before asking for the exact load.
