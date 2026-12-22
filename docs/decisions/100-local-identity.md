# 100 · Local development signing

**Opt-in offline verification · 2026-12-22 · A03, S01–S04**

The owner approved an existing Apple Development identity for local
sandboxed checks only. No enrollment, account changes, certificate creation,
new entitlements or distribution. Keep the default build ad hoc. A request
for the development build requires exactly one valid matching identity.
Stop that build on failure, without affecting the ordinary offline suite.

## Authenticate the client

[ADR 086](086-production-launch.md) explains the circular app hash.
The local identity's designated requirement specifies the identifier,
Apple generic anchor, leaf common name and Apple intermediate field
1.2.840.113635.100.6.2.1. Instead of recording a person's name, bind the
exact leaf certificate and its team, retaining the anchor and intermediate.
The system signer and Security framework supply and check the certificate
identifier. No custom cryptography. A different certificate, including a
renewal, requires a fresh verified build.

The [packager](../../crates/platform-macos/Renderer/package.sh) embeds the
leaf and team values in the signed service only. Do not commit them.
A separate compile flag requires both even when the Info.plist fields are
missing or malformed. Validate syntax before constructing the requirement.
Keep the exact caller identifier, paired build UUID and both nested code
hash checks. Only the local signing build uses the dedicated signedcheck
namespace. This keeps test containers separate from the ordinary reader.

## What the controls mean

The [driver](../../tests/packaged/development.py) verifies all three
signatures and entitlement sets. A static ad hoc copy still matches the
identifier and UUID but fails the signer rule. Never run a differently
signed app against the existing development container. An early attempt
timed out and is not evidence of rejection. The runtime negative control
keeps the real signatures and UUID, seals an incorrect leaf expectation
in the service, then updates the outer service pin. Require launch
interruption and zero accepted operations. The unchanged build must pass
the full raster comparison and recovery after active Stop.

This is evidence for the sealed diagnostic only. It does not validate
distribution trust, protect a path between verification and execution,
or enable the broker, remote input or public scripting.
