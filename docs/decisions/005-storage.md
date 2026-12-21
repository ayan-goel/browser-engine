# 005 · Separate application records from website data

**Proposed · 2026-12-21 · [P01–P04](../../SPEC.md#data)**

## Context

Session recovery is useful after a crash, but a recovery file can become a
second history database. Query strings, titles and authentication callbacks
can contain information that users never intended to retain.

## Decision

Use transactional local application records for the normal profile. Let WebKit
own its website data. Keep the custom reader stateless initially. Persist only
eligible normal-session metadata and restore lazily after rechecking policy.
Use memory-only application records and a distinct nonpersistent WebKit store
for private sessions. Remove pending restore data when clearing history.

## Alternatives

Serializing complete tabs would save more state while retaining form contents
and stale authority. A shared cookie jar would blur engine boundaries. A single
JSON file is easy to inspect but complicates atomic multi-record deletion,
history queries and schema changes.

## Consequences and review

Some URLs cannot be restored without changing their meaning. Skip them and
make the omission visible. Private sessions still allow explicitly saved files.
Test interrupted saves, clearing while a write is pending and final private
window closure before enabling persistence. Revisit the schema when retention
and search requirements are decided.
