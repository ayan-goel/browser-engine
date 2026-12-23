# 158 · Verifier linkage audit

**2026-12-22 · M4 · F03, S04 · Local self-audit**

[ADR 150](150-mac-crypto.md) approved a disposable static libcrypto
experiment. [ADR 148](148-offline-trust.md) covered an Apple trust
experiment. Neither authorizes those checks in the browser. A Cargo
graph alone misses native links. The [artifact report](140-signed-evidence.md)
lists direct imports, but a static archive can leave no such path.
Security.framework already participates in code signing checks.

## Decision

Require the same [inspection](../../tests/composition/linkage.py) on
the signed reader, the three roles of each ordinary packaged fixture
and all five composition roles. Cover the instrumented composition as
well as the ordinary one. Require one regular arm64 executable per
inspection. Reuse the direct-load path check. Reject direct libcrypto
and libssl dylibs. Read all symbol names, including definitions, with
`nm -j`. Look for OpenSSL function families and the specific platform
trust and revocation APIs. Keep code signing calls such as
SecStaticCodeCheckValidity distinct from SecTrust evaluation. Do not
export symbol tables or build paths.

Run the same inspection on both offline controls before executing them.
Require OpenSSL initialization, SCT validation and CRL verification in
the static reference. Require SecTrust evaluation and revocation policy
creation in the Apple evaluator. Reject either family in the other
control. This checks that the local tools can recognize the capabilities
being excluded. Missing evidence or a changed control stops the check.

An exact symbol table snapshot would conflate unrelated compiler churn
with use of the test-only APIs. A narrow check costs additional tool
invocations and cannot detect renamed, hidden, stripped, dynamically
resolved or transitively loaded implementations in general. It cannot
establish what executed, identify every capability in a binary or
supply caller and launch binding. Keep the [self-audit](../self-audit.md)
and the [production gates](../gates.md#personal-self-audit) open.
