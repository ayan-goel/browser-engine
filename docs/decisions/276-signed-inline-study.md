# 276 · Signed inline worker study

**Offline Mac study · 2026-12-27 · M5 · J01–J03, S01–S04, R08–R09, V01–V04**

Exercise the [one-shot worker](275-inline-worker.md) separately from
the browser on Apple Silicon. A compiled VM check cannot show whether
the actual executable can run after installing all process restrictions.
A test inside the picked-file host would mix two different authorities.

## Launch

Archive the intended tree and build the reserved release worker in a
private temporary directory. Copy only this executable and the fixed
study property list into the app. Reuse the existing script test identity
to keep the number of sandbox containers fixed. Sign ad hoc with hardened
runtime and only App Sandbox. Verify the signature, identity, grants
and linked libraries before the first run and after the last.

Use a fresh process per synthetic page, an empty environment, no extra
descriptors and three dedicated pipes. Withhold the document until the
worker returns the exact expected readiness record. Its own sandbox
checks, descriptor limits and watchdog run before this point. No local
file grant, page URL, user input or account participates.

## Checks

The parent allows five seconds including launch and reaping. The
worker's existing two-second wall limit still applies. Bound the request
to one write of at most 512 bytes so the driver never waits for a
second write to drain. Compare the frame header before reading the
fixed pixel count, then check child status and EOF on both output
pipes. Refuse any surplus or diagnostic byte. Never print page output.
Kill and reap only the owned child on a driver failure.

Require four exact solid frames after a promise and later DOM update
under the independent style masks. Stop a waiting worker before input.
Check truncated and surplus requests, a wrong generation, unsupported
metadata, a throw and a task deadline. Require a fresh green frame
without prior globals or network and host APIs.

## Limits

This harness supplies known literals in place of the broker. It does
not establish the identity of a production sender, verify the final
browser launch route, prove cross-document storage isolation or approve
a public load. The reused test identity is suitable only for synthetic
data. Keep the application and first trial disconnected.

See [reproduction](../verification/script.md#signed-inline-worker-study)
and [results](../progress.md#signed-inline-worker-study).

[ADR 277](277-inline-pipeline.md) repeats the signed exchange with the Rust broker and synthetic HTTP responses.

[ADR 286](286-inline-identity.md) checks the running worker before synthetic delivery. Production launch remains open.
