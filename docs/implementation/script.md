# Script fixtures

## M5 worker

The [supervisor](../../crates/script/tests/supervisor/mod.rs) launches only
[compiled cases](../../crates/script/src/main.rs). A [VM](../../crates/script/src/runtime.rs)
drains native jobs after each task and advances [virtual timers](../../crates/script/src/tasks.js).
The queue appends nondecreasing deadlines, removes a dispatched callback
at the head and counts only the live suffix. Earlier deadlines still need
ordered insertion. Cancellation searches only live timers.
A [single-use child](../../crates/script/tests/supervisor/child.rs) checks
output and retires a [running timer](../../crates/script/src/navigation.rs)
before starting its replacement. See [ADR 023](../decisions/023-script.md) and the
[signed check](../verification/script.md#m5-script-experiments). No browser call path exists.

[Document edits](../../crates/engine/src/html/dom/mutation.rs) preflight the
existing arena and invalidate computed state via `Document::take_dirty`.
Only ASCII element and attribute names starting with a letter and continuing
with letters, digits, hyphen, underscore or colon are accepted for edits.

The [bindings](../../crates/script/src/dom.rs) expose only document-local
wrapper indices to the [element and event subset](../../crates/script/src/dom.js).
[Fixture pages](../../crates/script/src/page.rs) execute a snapshot of inline
sources and check text and pixels at explicit task boundaries. An uncaught
script or render error terminates the case with a fixed failure status.

The [MDN case](../../crates/script/src/page/mdn.rs) runs a [pinned page](../decisions/080-offline-page.md)
through that same parser and VM. For `document.querySelector`, accept one
tag of ASCII letters, scan the connected tree in document order and reuse
the first matching element's wrapper. Compare HTML tag names without
case distinctions. Missing elements yield null and unsupported selector
strings throw SyntaxError. The driver keeps only a weak owner reference
and a generation-bound paragraph handle across replacement.

[Offline bindings](../../crates/script/src/offline.rs) store synthetic edits
by node handle. Charge the full edit before stripping line breaks. Borrow
unchanged input values while encoding. Serialize named, enabled
descendant text inputs in tree order with the [form encoder](../../crates/script/src/offline/encode.rs). Only a
non-cancelled submit event can record a form. Fetch reads one compiled
string on a virtual timer and permits one response text consumption.
The [request cases](../../crates/script/src/requests.rs) invoke submission
explicitly and return a fixed mismatch status without printing form data.

The [admission guard](../../crates/script/src/admission.rs) counts timers
and outstanding promise creations separately from exposed JS reservations.
See [ADR 034](../decisions/034-job-admission.md) for the limits of this estimate.
