# 293 · Keep inline script code out of the static trial

**Offline checks · 2026-12-27 · M4, M5 · J01–J03, S01–S04, V01–V04**

[Public script approval](272-inline-script-policy.md) leaves the
[first trial](244-live-path-app.md) static. Checking the executable list
alone can detect an extra worker, but a change inside an existing role
could keep every program name and signing entitlement.

## Independent checks

Check the workspace graph for the default and reserved script builds
separately. Require a single inline binary at the reviewed source path,
selected only with the reserved VM feature. Check all three QuickJS
packages and the existing App Sandbox grant. Keep script dependencies
out of the static roles.

Look for two embedded source fragments from the DOM bootstrap and
event dispatcher. The [one-shot worker](275-inline-worker.md) evaluates
both from included source. Require both fragments in the actual
release executable and repeat on the signed study copy. Refuse either
fragment in any of the five static roles during bundle inspection.
Keep the existing socket code checks independent.

A source change may retire a fragment. The positive check then fails
and the marker needs review. This covers accidental inclusion of the
current bindings. It cannot detect every possible interpreter, prove
that a program cannot execute scripts or replace review of the final
signed build. No permission, activation or trial step changes.

See [verification](../verification/script.md#static-trial-script-exclusion)
and [results](../progress.md#static-trial-script-exclusion).
