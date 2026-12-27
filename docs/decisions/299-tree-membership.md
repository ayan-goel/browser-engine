# 299 · Live tree membership during dispatch

**Offline workers · 2026-12-27 · M5 · J01–J03, R03, S03, V01–V04**

Add [contains](https://dom.spec.whatwg.org/#dom-node-contains),
[isConnected](https://dom.spec.whatwg.org/#dom-node-isconnected) and
[ownerDocument](https://dom.spec.whatwg.org/#dom-node-ownerdocument)
for supported HTML elements and their document. A delegated listener
can distinguish a node it still owns from a node that was on the
[event path](285-document-delegation.md) before another callback moved it.

## Current ancestry

Check the receiver and argument against the existing wrapper registry.
A node contains itself. A null argument returns false. Missing arguments
and non-node objects throw TypeError. The document contains itself
and every connected element. An element never contains its document.

Walk current native parents from the candidate, stopping at the first
match or the end of the chain. This costs a walk up to the tree depth
bound without allocating wrappers for ancestors or calling page-defined
getters. Reusing the saved event path would give stale answers after a
listener moved or removed a node. The dispatcher still uses that saved
path for the rest of its own delivery.

## Ownership

The worker has one document for its lifetime. The document is connected
and its ownerDocument is null. Elements retain the original document
even if removed or if the global document property changes. A detached
subtree preserves internal ancestry. Reattaching it restores connection
for its descendants. Both state properties are read-only accessors.

No shadow roots, cross-document adoption, new event sources, IPC or
script permissions. This uses the existing DOM in all three offline
workers. The browser and static trial remain disconnected.

See [checks](../verification/script.md#tree-membership) and
[progress](../progress.md#tree-membership).
