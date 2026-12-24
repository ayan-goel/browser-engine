# 175 · Pair the embedded renderer with the local development identity

**2026-12-22 · Opt-in, offline · M4 · A03, R08–R09, S01–S04**

[The ad hoc pair](169-xpc-raster.md) removes the second executable
lookup. A fresh signing identifier and a build UUID cannot identify a
publisher. Apply the [local development constraint](168-team-seal.md)
to the responsible application and the existing certificate check to
the XPC caller. Leave the original test available without a signing
account. No normal build selects a signer.

## Signing and connection

Only the explicit local option may use the already approved Apple
Development identity. Require the existing unique selection and the
ordinary signed chain check. Use a private temporary service signature
to obtain its team. Bind the caller certificate and team into the
service's signed plist. Require the app role and that team together in
the service's responsible constraint. Verify the complete decoded
constraint and both final signatures. Neither role receives a grant
beyond App Sandbox. No new certificate, account or installation.

The [service signature](../../tests/xpc-raster/development.py) covers
its checker, interpreter and single embedded guest. Insert that final
CDHash into the signed client. No reverse CDHash is possible because
it would introduce a signing cycle. Both roles have distinct [fixed identifiers](../verification.md#effects-on-the-mac)
and matching build UUIDs. Do not export signer or team details.

Before connection the [client](../../tests/xpc-raster/client/main.swift)
uses the same exact role and service CDHash for a strict offline static
check and its XPC message requirement. Include that static check in
the existing five-second budget. The service requires the app identifier,
build UUID and the existing development signer requirement before
resuming its end of the connection. Reuse the ordinary synthetic frame
and require the same explicit spent reply on a second operation.

## Limits

The OS controls service activation and lifetime. Static preflight checks
the file at that instant. Message admission and a constraint on the
responsible app do not bind the exact service before entry. Single use
within one activation proves neither exit nor availability of a fresh
one. Keep [the worker requirements](../gates.md#m4-and-m5--shared-isolation)
open, including cancellation, per-process accounting and storage denial.
The trial has no user document, generic request method or network
authority. See the [procedure](../verification/renderer.md#embedded-xpc-raster).
