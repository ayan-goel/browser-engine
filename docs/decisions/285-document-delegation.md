# 285 · Document event delegation

**Offline study · 2026-12-27 · M5 · J01–J03, R03, R05, S03, V01–V04**

Extend [document readiness listeners](282-document-ready.md) to receive
events on connected elements. Reuse [the existing listener rules](204-dom-actions.md)
and follow the [DOM dispatch order](https://dom.spec.whatwg.org/#concept-event-dispatch)
within the supported HTML tree.

## Path and dispatch

Collect the current native parent chain once before the first listener.
Use the existing element registry for wrappers. Include a separate end
marker only on reaching the document root. Detached subtrees stop at
their own root. Foreign parents retain the existing traversal boundary.
Only the one-shot worker installs the document as a target.

Capture proceeds from the document down to the parent. Target listeners
run next. Bubbling returns up the same path only when requested. Events
dispatched directly at the document have no further ancestors. Removing
a target or attaching it elsewhere never reroutes an in-flight event.
A nested dispatch takes a new path. [closest](284-element-ancestors.md)
also continues to use the live tree.

A loop through exposed parentElement getters would let page code
supply a different path. A new native walk costs temporary storage
proportional to the existing tree depth bound. It completes before
any callback and releases its borrow before returning the indices.
Keep the [dispatcher](../../crates/script/src/dom/dispatch.js) private
to the DOM setup. No global constructor, hardware event or permission
is added. The existing time, job, memory and depth limits remain.

## Scope

No window, shadow DOM, default navigation or external input. The ordinary
compiled cases and picked-file worker keep their element-only paths.
Public access and script execution remain disabled.

See [tests](../verification/script.md#document-delegation) and
[progress](../progress.md#document-delegation).

[ADR 299](299-tree-membership.md) distinguishes live tree membership from the saved path during dispatch.
