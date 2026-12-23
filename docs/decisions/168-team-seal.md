# 168 · Add team identity to the local launch rules

**2026-12-22 · M4 · A03, S01–S04 · Opt-in local development test**

Extend the [ad hoc study](161-service-seal.md) on the approved local
development build. A signing identifier by itself does not establish
a publisher. Require the existing team in conjunction with that role
on each reverse edge. Retain the service's exact leaf check on XPC
callers and the nested CDHash checks on the forward edges. No identity
selection in a normal build, certificate changes, grants, public pages,
release or distribution.

## Procedure

First run the [ordinary signed composition](096-signed-pages.md),
including both existing caller controls. Only after success make a
private disposable copy of that five-role package. In the [new check](../../tests/service-seal/team.py)
verify that the two services already agree on the local team and
selected development leaf. Never take a signing credential from a
download, unverified role or user-supplied command argument.

Sign inside out. Give Raster and Controlled a parent constraint that
requires their respective service identifiers and the team. Give
Launcher and Broker a responsible constraint requiring the application
identifier and that same team. Use the same sandbox inputs, hardened
runtime, existing leaf and no timestamp. Require the leaf, Apple chain,
role and team on all five roles. Each nested change requires a new hash
in the enclosing plist. The parent requirements cannot name the outer
CDHash without creating a cycle. The OS-managed XPC relationship is
distinct from the direct service-to-tool relationship.

Verify each embedded rule's full decoded dictionary, slot, role and
team. Accept either order of the two dictionary entries. Reject extra,
missing or repeated facts. Preserve the build UUID and check all nested
pins, grants, direct imports and signatures before launch and after exit.
Run the same offscreen client on the copy and require the same nonempty
successful receipt. Keep team and leaf values and tool diagnostics local.

## Limits

A second signing pass and page run add cost but keep the ordinary
reference separate. The positive comparison exercises the intended
configuration. It does not test launch denial under mismatched rules.
Caller refusal controls ran on the ordinary package. A team may sign
multiple binaries. Constraining the parent of a genuine tool cannot
make its service select that exact tool. Keep [production launch and
lifetime requirements](151-raster-owner.md) open. See the
[procedure](../verification.md#development-launch-rules) and
[observations](../progress.md#development-launch-rules).
