# 004 · Gate network and scripting separately

**Proposed · 2026-12-21 · [A03](../../SPEC.md#component-contracts), [S01–S04](../../SPEC.md#security)**

## Context

A document can consume resources or expose a decoder bug without running
JavaScript. Executing page code adds a second family of risks. Passing a layout
suite says little about either boundary.

## Decision

Allow an in-process reader only for controlled bundled fixtures. Require a
sandboxed document process and a validating resource broker before loading
arbitrary HTTPS bytes in the custom engine. Allocate a fresh renderer for each
new public document initially. Require isolated offline script trials before
considering a separately reviewed public scripting mode.

The shell grants capabilities. The renderer can request a resource but cannot
open a socket, choose a filesystem path, read profile state or create a grant.
Treat oversize, stale and unauthorized messages as failures.

## Alternatives

An unrestricted worker thread shares the application's authority. Immediate
process pooling lowers startup cost but complicates attribution and cleanup.
Postponing all rendering until the full sandbox exists would delay harmless
offline algorithm work.

## Consequences and review

Independent processes add memory and launch costs. Verify the actual operating
system restrictions and negative cases on the target Mac. If the platform
cannot enforce them, keep the reader offline. Consider reuse only after measuring
the cost and demonstrating state separation across navigations.
