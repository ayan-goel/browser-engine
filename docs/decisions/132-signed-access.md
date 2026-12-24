# 132 · Local signing, external access and bound Raster

**Superseded on 2026-12-24.** The signed access build now uses the
[confirmed launch](236-worker-contract.md#as-built) that the services use.

**M4 · A03, S01–S03 · Test only**

[ADR 129](129-composition-access.md) checks five instrumented processes.
[ADR 128](128-bound-raster.md) changes who launches and reaps Raster.
Exercise that owner with the existing Apple Development signer to check
the actual combination. A successful test of either part alone cannot
show what the other did to the child's sandbox.

Use the [access harness](../../tests/composition/access/run.py) with
`--signed-bound`. The default remains ad hoc. Select one existing local
identity using [ADR 100](100-local-identity.md). Keep the development
bundle identifiers separate from the ad hoc containers. Supply the
selected public identifier to the verifier through the private test
directory and remove that file before running the test. Do not log
the selection or infer a signing identity from a received bundle.

Both builds use the same v4 admission and transfer code. Link the
ordinary C owner only for the ad hoc case. In the explicitly signed
case require the Foundation launch requirement and resource check
imports, reject the competing owner imports and repeat the two
[wrong caller controls](107-composed-pins.md). Only the sandboxed
roles use the development identity. Both unsandboxed positive controls
remain ad hoc and receive no signing identifier as input.

The signed package still contains test entry points. The issuer and
transport are synthetic. No unmodified-product claim, live access,
new entitlement, production launch change or distribution. In particular
the broker retains its existing child owner. The Foundation termination
and per-child accounting limitations still apply. These observations
do not cover simultaneous residency, all IPC cases or storage sharing.
