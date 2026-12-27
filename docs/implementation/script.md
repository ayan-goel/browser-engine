# Script fixtures

## Candidate documents

[Offline admission](../../crates/script/src/public/document.rs)
combines the response check and style restrictions with a
[bounded HTML source snapshot](../../crates/engine/src/html/token/inline.rs).
The [sender](../../crates/script/src/public/handoff.rs) takes the final
HTML from the broker. The [receiver](../../crates/script/src/public/wire.rs)
checks the opening against the expected binding before document
admission. The sender runs only in tests. The separate
[one-shot executable](../../crates/script/src/inline_page.rs)
uses the receiver after confinement, with no browser integration.
See [ADR 275](../decisions/275-inline-worker.md), [ADR 273](../decisions/273-script-document.md)
and [ADR 274](../decisions/274-script-handoff.md).

The [integrated driver](../../crates/script/src/public/pipeline.rs)
uses synthetic broker responses in the disposable reserved build.
Only test code can start the [child owner](../../crates/script/src/public/child.rs).
See [ADR 277](../decisions/277-inline-pipeline.md).

## M5 worker

The [supervisor](../../crates/script/tests/supervisor/mod.rs) launches only
[compiled cases](../../crates/script/src/main.rs). A [VM](../../crates/script/src/runtime.rs)
drains native jobs after each task and advances [virtual timers](../../crates/script/src/tasks.js).
The queue appends nondecreasing deadlines and inserts earlier ones after
their peers. Remove timeouts before calling them. Keep a running interval
at the head until cancellation or reinsertion so both guards still count
it. The [compiled checks](../../crates/script/src/runtime/timer_turns.rs)
exercise argument lifetime, shared cancellation and turn limits under
[ADR 205](../decisions/205-timer-turns.md).
A [single-use child](../../crates/script/tests/supervisor/child.rs) checks
output and retires a [running timer](../../crates/script/src/navigation.rs)
before starting its replacement. See [ADR 023](../decisions/023-script.md) and the
[signed check](../verification/script.md#m5-script-experiments). No browser call path exists.

[Sessions](../../crates/script/src/session.rs) keep one compiled document
alive for [fixed messages](../../crates/script/src/wire.rs) and paint after
each task. The [host slot](../../crates/script/tests/host/slot.rs) and
[process owner](../../crates/script/tests/host/peer.rs) are test code shared
with the [Mac stage](../../tests/macos/script/ScriptStage.swift). See [ADR 098](../decisions/098-script-session.md).

The [catalog](../../crates/script/fixtures/catalog.html) handles delegated
clicks on saved essays. Fixed inputs select consecutive rows. The worker
uses the session width for screen styles and layout. The [supervisor](../../crates/script/tests/supervisor/session/catalog.rs)
compares native blocks with the complete button and status frames and
rejects stale operations across processes. See [ADR 218](../decisions/218-script-catalog.md).

[Document edits](../../crates/engine/src/html/dom/mutation.rs) preflight the
existing arena and invalidate computed state via `Document::take_dirty`.
Only ASCII element and attribute names starting with a letter and continuing
with letters, digits, hyphen, underscore or colon are accepted for edits.

The [bindings](../../crates/script/src/dom.rs) expose only document-local
wrapper indices to the [element and event subset](../../crates/script/src/dom.js).
[Fixture pages](../../crates/script/src/page.rs) execute a snapshot of inline
sources and check text and pixels at explicit task boundaries. An uncaught
script or render error terminates the case with a fixed failure status.

The [MDN form](../../crates/script/src/page/mdn.rs) and
[MDN tiles](../../crates/script/src/page/delegation.rs) run through that
same parser and VM. The [element bindings](../../crates/script/src/dom/elements.rs)
use the [simple selector](../../crates/engine/src/css/selector.rs)
for one tag, ID, class or attribute test below a document or element.
The [compiled checks](../../crates/script/src/dom/lists.js) cover static
lists and live [dataset](../../crates/script/src/dom/dataset.js) properties.
The [attribute bridge](../../crates/script/src/dom/attributes.rs) shares
the existing document ledger. Element batches go through the native
preflight in [ADR 208](../decisions/208-dom-lists.md). Child lookup
skips text and reuses the document's wrappers. Both drivers check ownership
and a generation-bound handle across replacement.

The [form reference](../decisions/210-form-paint.md) includes the
visible submit caption and collapsed spaces before the two controls.
Painting reads content attributes. The separate fixture value map does
not dirty the document or alter a field's displayed content.

The [tile driver](../../crates/script/src/page/delegation.js) fixes the
random samples after page setup. The page listener writes
`event.target.style.backgroundColor`. The setter accepts three unsigned
decimal bytes in comma-separated `rgb()` with optional spaces and writes
through the existing attribute edit budget. It can replace an empty style
or its own single declaration. Invalid colors or other declarations cause
a TypeError without an edit. No general style getter or CSSOM is exposed.
See [ADR 084](../decisions/084-mdn-delegation.md).

The [DOM action driver](../../crates/script/src/page/actions.rs) checks
[listener identity and dispatch cleanup](../../crates/script/src/page/listeners.js)
and [class mutations](../../crates/script/src/page/classes.js). The VM
keeps event state in a weak map and checks snapshot entries against
each target's live registration set. The [token list](../../crates/script/src/dom/classes.js)
reads the current attribute for every operation. Writes share the native
attribute budget and dirty flag. See [ADR 204](../decisions/204-dom-actions.md).

The [keyboard case](../../crates/script/src/page/key_events.rs) checks
the [synthetic edit sequence](../../crates/script/src/page/key_events.js)
through the same dispatcher and bounded value setter. It reads rendered
trace text after each turn and checks the local request counters.
See [ADR 209](../decisions/209-key-events.md).

The [reading queue](../../crates/script/src/page/reading_queue.rs)
checks the [interaction across turns](../verification/script.md#reading-queue-controls)
using literal script-free page references and discarded VMs.
The [Mac observer](../../crates/script/macos/observe.py) includes
the combined case and its separate listener and interval controls.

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

The [document study](../../tests/offline-document/install.py) patches an
archived copy of this worker that already has the [native reservation](../decisions/224-vm-queue.md).
It adds a private pipe reader and one reply. The ordinary worker has no
such mode. See [ADR 228](../decisions/228-offline-document.md).

## Local page worker

The [local page executable](../../crates/script/src/local_page.rs) serves
one [picked file](../decisions/235-local-file.md) in one process. The
[build](../../crates/script/reserve/build.sh) patches digest-checked archives
in a private tree, so the ordinary Cargo inputs stay unpatched. The
`reserved-vm` feature does not compile against the published wrapper.

[Confinement](../../crates/script/src/local/confine.rs) runs first. It
starts the watchdog, lowers limits, proves file and socket denial and then
forbids every later descriptor. Only then does the worker announce itself.
The [session loop](../../crates/script/src/local.rs) reads one
[fixed header](../../crates/script/src/local/wire.rs) at a time and paints
after each task. The [task entry](../../crates/script/src/runtime/local.rs)
counts ordinary errors and ends the run at any limit.

A click has to find its element, but the display list keeps no element
handles. [Picking](../../crates/script/src/local/pick.rs) lays the page out
again with one color per element and reads the topmost one. That costs a
second layout per click and leaves the shared engine unchanged. An empty
part of a block also counts as a hit, because every box gets a background.

[Text fields](../../crates/script/src/local/fields.rs) store typing in the
`value` attribute so the next frame shows it. Elapsed time from the host
drives the [timer queue](../../crates/script/src/tasks.js), and a late
interval fires once instead of catching up.
