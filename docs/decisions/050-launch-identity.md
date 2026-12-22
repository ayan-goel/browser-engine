# 050 · Signing checks in the dedicated launcher

**Test only · 2026-12-21 · M4 · A03, S01–S03, V03**

Extend [ADR 049](049-launch-study.md) within its offline boundary. A service
name locates an endpoint and a PID helps check continuity. Neither establishes
the identity of the code sending a message.

## Bind the connection

Before resuming either end, set an
[NSXPCConnection signing requirement](https://developer.apple.com/documentation/foundation/nsxpcconnection/setcodesigningrequirement(_:)).
The service listener type cannot take the listener-wide requirement.
Install the check on its single incoming connection before dispatch.
Retain the PID checks and serial sequence independently.

- The client requires the launcher's signing identifier and CodeDirectory
  hash (CDHash) recorded in the signed app.
- The launcher requires the client's signing identifier and a matching
  build UUID from the client's signed Info.plist. Generate a fresh UUID
  for the study and seal the expected value in the service before signing
  the app. Pinning the final app CDHash in the service would be circular.
  The sandbox also prevents the service from reading the outer executable.
  Keep that restriction. The UUID is public and copyable. This checks a
  signed build attribute, without proving exact client code or authorship.

Use fixed identifiers and validate UUID and hash syntax before constructing
[requirements](https://developer.apple.com/library/archive/documentation/Security/Conceptual/CodeSigningGuide/RequirementLang/RequirementLang.html).
A malformed requirement can raise an exception. Missing pins fail closed.
The study takes no identity or executable path from a message.

## Verify the child

Seal the signed Raster CDHash in the launcher. Before each spawn use
[Security.framework](https://developer.apple.com/documentation/security/secstaticcodecheckvalidity(_:_:_:))
on the fixed nested executable with its signing identifier, CDHash, strict
validation and network access disabled. Require success before entering
the pipe and spawn code. A specific requirement failure returns an empty
reply with a reserved non-PID and zero timings. This adds work to each
request and keeps validation inside the client's deadline.

Static validation and path-based spawn are separate operations. Require
a trusted local build that stays unchanged through execution. This study
does not establish race-free execution, a trusted team, notarization or
resistance to re-signing. Keep [public access and distribution](../gates.md)
closed. See [controls and results](../progress/2026-12-21-launcher.md#launcher-identities).
