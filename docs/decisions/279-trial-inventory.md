# 279 · Signed network build inventory

**Offline tool · 2026-12-27 · M4 · A03, S01–S04, V01–V04**

The [composition inventory](140-signed-evidence.md) describes a controlled
child. A one-page build uses Network and different service code. Substituting
the controlled record would lose both the actual executable and its grants.
Keep the original role list intact and select a second fixed list for the
sockets variant. The [collector](../../tests/live-path/inventory.py) cannot
build or open an app.

## Record

Read the five signed arm64 executables and the exact renderer module.
Check deep signatures, the existing grants, identifiers, hardening, socket
placement, four pins and common build membership. Record the full
[app CodeDirectory digest](278-trial-identity.md), executable sizes and
SHA-256 values, direct system import lists, target, tool versions, release
profile, source tree, lock digest and guest size and digest. Require one
complete guest in Raster and none in the other four programs. Keep
account identifiers, signing details, private paths, publisher inputs,
hostnames and build UUIDs out of the report.

For the opt-in signed offline run, take the staged source identity before
building. Observe the sockets check package before and after the synthetic
runs. Compare the entire records and require the access controls to finish
before printing. This costs two inspections and reads of the signed files.

The separate trial report is read-only. It requires the existing readiness
lock on a clean committed checkout and the exact full signing digest from
packaging. Keep it local. Neither an offline inventory nor a matching trial
report permits a load. A mismatch ends the review.

## Limits

The signed offline test host contains checks and has no network grant.
It cannot stand in for the final build. The inventory assumes trusted tools,
checkout and caches. It cannot prove atomic file selection, identify code
loaded dynamically, demonstrate a runtime refusal, replace the dependency
review or authorize distribution. No change to refresh timing, approvals,
grants or the stop before step 9.

See [reproduction](../verification/shell.md#signed-network-build-inventory)
and [progress](../progress.md#signed-network-build-inventory).
