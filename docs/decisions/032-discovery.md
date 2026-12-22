# 032 · Discover resources inside disposable workers

**Adopted for controlled fixtures · 2026-12-21 · A03, F01–F04, S01–S03**

[Raster requests](025-raster-ipc.md) initially assumed a trusted manifest of
HTML references. Parsing HTML in the broker would give a malformed document
access to the process that authorizes resources. Instead, scan it with the
same engine in a constrained child. The first pass asks for stylesheet names.
The second computes display with the supplied sheets before identifying images.
The final raster worker receives the approved responses. Repeated parsing costs
two process launches but avoids keeping a privileged connection open to an
untrusted renderer. Revisit after measuring this cost on the target Mac.

The shell chooses a scan mode before spawning. Version 3 keeps the v2 request
shape but uses distinct request and reply tags for each role. Return only a
bounded list of unique local references, no absolute destinations or executable
actions. Reject hidden base changes and HTTP-equivalent policy directives.
The parent validates all names again. A name confers no privileges. Every
request still requires the [broker](022-offline-broker.md) to validate the
destination, origin, peer and byte budget. A worker cannot bypass the public
gate. Image selection currently tests display, not viewport intersection.
