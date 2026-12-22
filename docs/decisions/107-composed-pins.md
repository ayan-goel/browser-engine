# 107 · Caller checks in the composed client

**M4 · A03, S01–S03 · Offline development build only**

[ADR 100](100-local-identity.md) tests a single launcher. The [page session](096-signed-pages.md)
also depends on a broker. Give each service an independent negative control
in the opt-in locally signed build. The ordinary build still uses ad hoc
signing. Do not launch a different signer against an existing container.

## Control design

Start with the ordinary success run. [Clone](../../tests/composition/pins.py)
that private test bundle twice, once for each service. In each copy change
only the chosen service's expected certificate to an all-zero value.
Use the original signer to reseal that service, refresh its enclosing hash
pin and reseal the host. Retain build IDs, team, hardened runtime, roles,
sandbox grants and both child hashes. Check all five signatures again.
The signing identity comes from the build's selection, never a fixture.

The [test host](../../tests/composition/Caller.swift) checks its own signed
code against both service requirements. Exactly the altered one must
give the specific requirement mismatch. Other signature errors fail.
Use the same fixed navigation and require the following observations.

- Broker refusal returns no URL, media, status detail, style mask or body.
  Discard the failed connection. No renderer call is authorized.
- Launcher refusal follows a successful broker response. The first scan
  fails and the healthy broker must confirm cleanup before the failure
  reaches the observer.
- Both paths require Cancel and Unavailable for the same document, zero
  history movement, no commit and no retained page on close. A timeout,
  signal or missing role receipt fails the run.

An interrupted XPC call alone does not prove identity enforcement. These
controls check the requirement independently and compare the session
outcome. They cannot attribute an XPC interruption to a precise kernel
event, bind the later child launch, measure privileges at runtime or
establish that a production client is ready. No shipping binary changes.
