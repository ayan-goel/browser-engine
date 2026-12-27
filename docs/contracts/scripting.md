# Script experiments

**Public pages.** The [owner approval](../decisions/272-inline-script-policy.md)
covers JavaScript only in a separately verified, offline worker.
The [broker decision](../../crates/resources/src/broker/mod.rs) is
restricted to a current final HTML response. Treat errors and blocked
results as terminal for script eligibility. A candidate alone cannot
start a worker. No script mode exists in the public trial protocol.

**M5 component experiment.** The [script worker](../decisions/023-script.md)
accepts only compiled case names. The [MDN form](../decisions/080-offline-page.md)
and [MDN tiles](../decisions/084-mdn-delegation.md) run with synthetic input.
[Fixed sessions](../decisions/098-script-session.md) return one frame per task.
The [catalog session](../decisions/218-script-catalog.md) takes one click
per input, cycling through three compiled titles. Match compact screen
styles at the fixed frame width. Replace the selected detail on each
click and show the latest reading time only after a virtual turn and its
promise job. Reject late requests and replies across document replacement.
Require zero fixture reads and submissions at every checkpoint.
A separate test supervisor kills and reaps stalled children. Test QuickJS
limits and denial probes before interaction fixtures. No reader linkage,
runtime document input or public script mode.

**[Candidate documents](../decisions/273-script-document.md).** Check
the full 64 KiB UTF-8 document before passing any source onward. Refuse
NUL, conflicting metadata, unsupported contexts, incomplete tags, stale
policy and unknown style bits. Keep up to 16 classic inline elements,
16 KiB each and 32 KiB combined. Require a nonblank source and exact
agreement between normalized tokens and the parsed HTML tree. Retain
the original source list and both inline style restrictions. These
checks alone grant no script or transport authority.

**[Inline opening](../decisions/274-script-handoff.md#protocol).**
Check the 40-byte readiness record against a live single-use offer.
Verify tab, document, operation 1, view, style mask and expected HTML
length before transfer. Require the dedicated opening tag and an
exact body followed by EOF. Retire unexpected redirects. Test the
exchange only in memory until the signed endpoint checks pass.

**[One-shot worker](../decisions/275-inline-worker.md).** Require
the reserved VM and confinement before readiness. Execute the original
inline tasks in order with a microtask checkpoint after each. Abort on
a throw, unhandled rejection or resource failure. After all scripts,
[advance readiness](../decisions/282-document-ready.md) from loading
to interactive and complete. Send readystatechange at each transition,
with DOMContentLoaded between them. Drain microtasks after each event.
Then run [startup timers](../decisions/281-inline-startup-timers.md) due
at time zero, draining microtasks between callbacks. Retire later
timers and the VM before painting with the admitted style policy. Expect exactly
one BJF1 reply for the bound view, followed by EOF. Hold pixels until
the child exits successfully and the document remains current. Keep
this study outside the browser and static trial.

**[Live document roots](../decisions/283-document-roots.md).**
For one-shot HTML documents expose read-only documentElement, head
and body. Match direct children of the document or its HTML element.
Return null on absence and preserve wrapper identity across moves.
New style elements follow the response policy. New scripts remain inert.

**Fixture DOM edits.** Keep detached nodes addressable only by the original
document until teardown. Check cycles, subtree depth and arena budgets before
changing either parent. Bound cumulative new names, attribute values and
replacement text to 1 MiB of UTF-8 per document, including detached edits.
Signal dirty rendering on tree, attribute and text changes.

**Fixture interactions.** After parsing one compiled document, run classic
inline scripts in document order. Ignore external and module scripts.
Dispatch synthetic events over a fixed ancestor path. Drain promise jobs
before the next timer and re-render dirty content at task boundaries.
Replacing the test document retires its VM and callbacks before the next load.
For the mid-timer case only, permit a fixed one-byte signal from the running
callback. The supervisor must kill and reap its own worker before opening the
replacement, reject any other output and check fresh pixels and empty queues.
The signal carries no page data or authority.

**[Scoped DOM lists](../decisions/208-dom-lists.md).** Search descendants
in document order, excluding the receiver. Return null on a first-match
miss and a fresh static list from querySelectorAll. Unsupported syntax
throws SyntaxError even on an empty subtree. Preserve element identity
through detach, append and remove. Reject non-elements with TypeError
and cycles with HierarchyRequestError before moving any argument.
Reflect dataset properties through the same checked attribute store.
Retire snapshots and dataset references with the owning VM.

**[Attribute presence](../decisions/296-attribute-presence.md).**
Use removeAttribute to delete an existing supported attribute.
With toggleAttribute, invert presence unless a force value other
than undefined is given. Return the resulting Boolean. Preserve a
present value on a forced match. Do not repaint or charge a no-op.
Keep dataset, selectors and hidden content consistent with edits.

**[Reflected attributes](../decisions/298-reflected-attributes.md).**
Read id and hidden from the current element. Return an empty string
for an absent ID and never resolve an empty ID through getElementById.
Keep the until-found keyword distinct from true and false. The
renderer hides both present states until an explicit edit removes
the attribute. No automatic reveal or beforematch event.

**[Tree membership](../decisions/299-tree-membership.md).**
Include the receiver itself in contains. Use current native parents
for contains and isConnected throughout dispatch. A detached subtree
retains its internal relationships and original ownerDocument until
the VM ends. The document has no ownerDocument.

**[Element matching](../decisions/284-element-ancestors.md).**
Use the same simple selector syntax for matches and closest. The first
tests the receiver only. The second checks the receiver then its live
element ancestors. Return the existing wrapper or null, including on
detached trees. Neither operation changes a dispatch already in progress.

**[Document delegation](../decisions/285-document-delegation.md).**
Include the one-shot document before element capture and after bubbling
only if the original path reaches the document. Dispatch directly at
the document without ancestors. Nested dispatch sees current membership.

**[DOM actions](../decisions/204-dom-actions.md).** Match function callbacks
by identity with exact event type and capture on one element. Ignore
duplicates regardless of once. Snapshot each invocation separately and
skip removed records. Retire once records before callback entry. An
immediate stop also skips remaining callbacks in that invocation.
Reject active-event reuse with InvalidStateError. Preserve cancellation
when resetting the phase, current target and stop flags on exit.

Reflect className as a string and use HTML name matching for hasAttribute.
Keep one live classList per wrapper. Support contains, variadic add and
remove, toggle with optional force and [ordered replacement](../decisions/300-class-replacement.md).
Read distinct tokens with length and item. Reflect raw class text
through value and string conversion. On a replacement collision keep
the earlier position. Compare tokens case-sensitively,
splitting on tab, line feed, form feed, carriage return and space.
For edits reject empty tokens with SyntaxError and embedded separators
with InvalidCharacterError before writing any part of a batch.
Use one checked class write for a changed serialization. Throw TypeError
on a refused edit and preserve the old attribute and rendering state.

**[Synthetic editing](../decisions/209-key-events.md).** UIEvent inherits
Event with integer detail (default zero) and null view. KeyboardEvent
and InputEvent inherit UIEvent. Both expose isComposing. KeyboardEvent
copies key, code, unsigned location, repeat, altKey, ctrlKey, metaKey
and shiftKey. Match Alt, Control, Meta and Shift exactly in getModifierState.
Return false for other names. InputEvent copies inputType and nullable
data. Default strings to empty except for null data, flags to false and
location to zero. Keep these fields read-only and isTrusted false.
The fixture controls edits and checks both cancellation points. Dispatch
has no implicit default action.

**Virtual timers.** Follow the [compiled timer contract](../decisions/205-timer-turns.md).
Both setters forward arguments and share handles. Either clear function
can remove an interval during its own callback. Rearm surviving intervals
after the callback and before jobs. A zero interval uses a separate turn
for every firing. Refuse unsafe deadlines and stop before turn 1,001.

**Fixture submissions.** In the compiled case only, support text input
values, cancelable requestSubmit and UTF-8 URL-encoded GET and POST to
`fixture://reader/submit`. Resolve GET fetch only to `fixture://reader/data`.
Drop fragments. Reject other paths, origins, options and methods locally.
Limit cumulative text input edits and each encoded form to 8 KiB,
with at most eight submissions per document. Keep request comparisons
inside the worker and discard all data on replacement. Even a mismatched
request must fail silently with a fixed status. Reopening the form fixture
requires a new explicit test action to submit.

**Fixture job accounting.** Keep the combined timer and reaction admission
check and per-checkpoint job limit. Also stop the fixture on more than 1,000
timers plus observed unfulfilled promises, including async functions.
Treat this as a conservative secondary limit. It cannot prevent every
VM-internal enqueue. Arbitrary script inputs remain disabled.
