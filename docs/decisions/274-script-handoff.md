# 274 · Inline script handoff

**Offline exchange only · 2026-12-27 · M5 · J01–J03, F02, S01–S04, V01–V04**

Connect [header classification](272-inline-script-policy.md) and
[document checks](273-script-document.md) in memory using synthetic HTTP
responses. No new command in the browser, broker or either script binary.
No network request, VM execution, sandbox proof or change to the trial.

## Sender

Bind a trusted tab, document generation and viewport to one scheduled
request. Consume only the expected current ticket. A redirect is not a
document. If the terminal consumer gets one, cancel the scheduler's new
hop. An earlier hop cannot consume a later one. Require final HTML and
the current response decision. Move the response body directly into a
private, single-use offer with its style mask. A sender taking a body
and a separate eligibility flag could pair different responses.

The owner must assign fresh generations and pass the expected binding
independently to the worker. Compare the whole readiness record with
the offer, then recheck the live broker generation before writing
anything. A replacement invalidates a waiting offer. Consume it even
on failure. Close the request pipe after the message and never retry.

## Protocol

Use a new single-operation format, independent of the static v3 and v4
pipes, the compiled cases and the picked file. Both records have this
40-byte little-endian layout. The readiness record carries no payload.

| Bytes | Meaning |
| --- | --- |
| 0–3 | BJR1 for readiness, BJO1 for opening |
| 4–11 | Nonzero tab |
| 12–19 | Nonzero document generation |
| 20–27 | Operation 1 |
| 28–31 | Expected opening body length, 1–65,536 bytes |
| 32–35 | Width and height, each a 16-bit value from 1 through 2,048 device pixels |
| 36 | Integer device scale from 1 through 3 |
| 37 | Existing style restrictions, bits 0 and 1 only |
| 38–39 | Zero |

The receiver requires exact equality with its independent binding
before allocating. Read only the stated HTML bytes, require EOF,
then run the full document check. No URL, headers, path, credentials,
profile data or separate script list travel with the document.

## Remaining boundary

Matching headers provide correlation only. They cannot authenticate a
sender or detect replacement of equal-length content on an untrusted
channel. Require exclusive, authenticated pipes, verified launch and
confinement before trusting readiness or writing HTML. The test transport
uses memory buffers. It has no wall timer, reply decoder or process owner.
Add bounded stop, reaping, worker limits and current-generation reply
checks before activation. The first trial remains static.

See [checks](../verification/script.md#inline-script-handoff) and
[results](../progress.md#inline-script-handoff).

[ADR 275](275-inline-worker.md) adds an offline one-shot executable and frame checks without connecting it to the browser.

[ADR 288](288-inline-stop.md) adds cancellation checks during writes and a signed partial-transfer stop case.

[ADR 290](290-inline-destination.md) binds each operation to one host view lifetime through frame release.
