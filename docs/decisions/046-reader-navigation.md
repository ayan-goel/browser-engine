# 046 · Provisional fixture navigation

**Adopted for M2 fixtures · 2026-12-21 · B2, B5, N01–N02, A01–A03**

## One owner, one provisional destination

Keep the [reader](../../crates/browser/src/reader.rs) in charge of the
visible document and both history stacks. The first DOM root's non-recycled
identity names the tab for its lifetime. The current root separately identifies
input and idle renderer failures. A fragment keeps the root. A reload changes
it even at the same address. This avoids another global allocator and relies
on the engine's checked, process-wide [DOM generations](../../crates/engine/src/html/dom.rs).
These keys are local to the process and cannot authenticate a worker.

Begin navigation on the owner. A checked per-tab counter and a bounded hop
number identify one pending request. This lets repeat reads of the same
URL finish out of order without confusing their results. Redirects resolve
against the pending destination through the same bundled document policy.
The label may change, but the snapshot and history still describe the
visible page. Local fragment moves have no request to redirect.

## Transfer and revocation

Dispatch one owned [job](../../crates/browser/src/reader/navigation/prepare.rs)
per hop. It has fixture inputs and a weak reference to that hop. Dropping
the pending slot or switching hops revokes any queued job. Checking again
on return handles cancellation during preparation. A worker never borrows
the reader, chooses the history movement or retags its result. Stop and failure
consume only their own ticket. Tab teardown drops the slot automatically.

A queue of snapshots would retain obsolete documents. Joining each worker
on replacement would stall local input. Instead the reader stores one plan
and accepts only a matching completion. The caller must bound its worker
queue, release obsolete results and use equivalent font metrics. Running
fixture computation can finish after cancellation. Commit may repeat layout
on the owner if the CSS width has changed. This costs another layout but
preserves the latest zoom and viewport without repeating image decoding.

Use the final address to detect duplicate reads. Reload replaces the current
entry. Traversal consumes its target only on success and avoids pushing an
identical address onto the opposite stack. Use the destination anchor after
a redirect so another page's saved scroll cannot position the new document.
Only a committed snapshot is eligible for [profile policy](024-offline-profile.md).

At adoption the native caller ran every step synchronously.
[ADR 051](051-native-navigation.md) extends this to bounded native delivery. The failure cases
use synthetic events. This adds no broker connection, public input, UI,
worker launch, profile write or automatic recovery.

[ADR 217](217-reader-restore.md) retains a previous fixture layout while
keeping a fresh DOM root and the same dispatch and delivery checks.
