# 295 · Constrain a script worker copy to the test owner

**Proposed offline study · 2026-12-27 · M5 · J01–J03, S01–S04, V01–V04**

The [identity verifier](286-inline-identity.md) checks the running
worker. The [parent watch](294-inline-owner.md) observes continuity.
Neither tells a genuine worker which program launched it. Study the
reverse direction with the [parent launch constraint](161-service-seal.md)
on a separate disposable copy.

## Signing order

Use Cargo's machine-readable output to identify one release test
executable for the inline binary in the private archived tree. Sign
a copy ad hoc with hardened runtime and a fixed test owner identifier.
Require the exact owner CDHash and identifier together in the worker's
parent rule. An identifier alone is copyable. Validate the constraint,
sign with only the existing App Sandbox grant and inspect the complete
decoded rule in the parent slot. Refuse unknown formats or extra facts.

Keep the original synthetic cases and signatures separate. Compile
the independent verifier against the constrained worker's new pin.
This third executable avoids a circular hash dependency between a
parent containing a worker pin and a worker containing a parent pin.
The cost is trust in the private build directory and the verifier.
Neither the test owner nor the verifier ships in a browser.

Run only the integrated synthetic process case through the signed owner
copy. Require that exact test to pass and both pins to remain unchanged.
A zero exit with no matching test, an unavailable constraint or a failed
build ends the study. Do not substitute the earlier standalone result.

## Limits

Portable checks exercise the artifact selection and a synthetic display
format only. Mac validation of the actual constraint and its display
is pending. Even a positive run does not demonstrate kernel refusal
of a different parent. No deliberate launch violation or system report
collection in this study.

The owner is a test harness. Ad hoc signing establishes no publisher
identity. A production service still needs an authenticated caller,
verified worker selection, resource and storage isolation, and a
separate review of its actual signed path. No new permissions or
containers are needed. The first trial remains static.

See [checks](../verification/script.md#inline-worker-parent-rule)
and [evidence](../progress.md#inline-worker-parent-rule).
