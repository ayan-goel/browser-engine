# 309 · One document per reviewed attempt

The trial is complete. [ADR 311](311-reusable-https.md) replaces the single-page process for the browser.

**2026-12-28 · M4 · A03, F02–F03, S01–S04, V01–V04**

The [operator instruction](../trial-day.md#operator) replaces personal
typing in [ADR 301](301-trial-signing-consent.md) for this one test
page. The operator must check the exact source, full signed digest,
evidence lifetime, address and current approval before typing the
terminal confirmation. Keep the original hard stop for another site.

## Why a launch marker is insufficient

The first trial was opened once. Ayan confirmed he submitted twice.
Both actions could start a worker because the marker protects launch,
while the ordinary page session allows Retry. A second app window shares
the same broker and must share the same spent decision.

- Spend one opening at the [app owner](../../crates/platform-macos/LivePath/LiveHub.swift)
  before the first document leaves the main thread. Keep that decision
  through Stop, error, close and new windows. Never offer Retry.
- The [broker service](../../crates/platform-macos/Broker/Service/BrokerService.swift)
  already serializes opens and remembers the last document number.
  Under the single-document rule it refuses every subsequent open
  before assigning a worker. The caller cannot reconnect after loss.
- The [child](../../crates/broker/src/live/trial.rs) consumes its
  document allowance before evidence or DNS, even on failure. Each
  document redirect counts as another attempt, including an identical
  address. Only same-origin styles and images retain their own hops.
  All existing policy, status and peer checks continue to apply.

Removing the button alone would leave keyboard and second-window
paths. A separate signed control uses the same admission rules over
compiled replies, with no network grant or new sandbox identifiers.
Ordinary fixture retries remain covered independently.

## Retirement and reuse

Retire each application, its network child and its separate evidence
copy after the first outcome. Preserve the spent marker with the
local receipt. Never clear a mark to relaunch the same build. A new
attempt requires a known cause, reviewed correction and full checks,
a fresh private copy checked against the same original record while
valid, a new commit and signed digest. Never refresh the publisher
set as a side effect. Unexpected behavior stops the trial immediately.

See [checks](../verification/shell.md#trial-app-checks) and
[progress](../progress.md#trial-dns-and-single-submission).
