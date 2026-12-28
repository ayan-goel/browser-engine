# 301 · Prepare and sign before requesting the exact load

The trial is complete. [ADR 311](311-reusable-https.md) replaces the single-page process for the browser.

**Owner decision · 2026-12-27 · M4 · A03, F03, S01–S04, V01–V04**

At 19:34 Pacific time Ayan approved preparing and signing the one-page
build once the other checks pass. Only the broker service may carry
outbound access. He reserved a separate decision on opening it.

The former instruction on [trial material](../../crates/tls/src/certificate/trial/material.rs)
required the final load decision before filling in the reviewed
constant. The [approval digest](278-trial-identity.md) does not exist
until after signing. Use the [runbook order](../trial-day.md#the-single-load)
for these two decisions.

1. Keep the evidence constant empty until the preparation prerequisites
   have passed. A clean checkout, verified second batch, outstanding
   reviews and a reviewed change closing the runbook stop are required.
   This decision alone closes none of the technical checks.
2. Only then prepare private evidence for the reviewed page and record
   the proposed pins in a reviewed commit. Repeat the required offline
   checks before signing. Inspect the exact signed inventory, programs,
   permissions and dates. Leave the app closed.
3. Give Ayan the page, full commit, full signed CodeDirectory SHA-256
   and proposed deadline. Require a clear yes to that exact request.
   A rebuilt app needs a new request. Keep the one-use marker, fresh
   checks and the person's terminal confirmation.

The signed artifact would have broker network capability before
opening. Keep it local and under the owner's control. No automatic
launch, distribution, script execution, other host or extra attempt.
The unfilled bundle, source guard, offline builds and opening lock
are unchanged by this record.

See [current status](../progress.md#trial-signing-consent).

[ADR 307](307-preparation-review.md) records the offline prerequisites for this one snapshot.

[ADR 302](302-m01-scope.md) adds a narrow M01 issuing distribution point check and a single retry of the refused batch.

[ADR 309](309-trial-operator.md) records the later delegation for this test page. Keep all technical checks.
