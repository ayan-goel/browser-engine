# 282 · Inline document readiness

**Offline study · 2026-12-27 · M5 · J01–J03, R03, R08–R09, S01–S04, V01–V04**

A page can register an initialization listener while an inline script
runs. Expose the [document readiness states](https://html.spec.whatwg.org/multipage/dom.html#current-document-readiness)
in the one-shot worker. Reuse the [listener records](204-dom-actions.md)
so removal, duplicate callbacks, capture and one-shot behavior agree
with the existing element dispatcher.

## Order

Install the document as an event target only when the one-shot worker
takes the private setup handle. Report loading while the original
script snapshot runs. Keep the state in a closure behind a read-only
getter. Retain one bound dispatch function inside the VM so replacing
a public method cannot suppress or advance the automatic transitions.

1. Report interactive and dispatch readystatechange.
2. Dispatch one bubbling, noncancelable DOMContentLoaded at the document.
3. Report complete and dispatch readystatechange.
4. Run the [startup timer turns](281-inline-startup-timers.md) and paint.

Each step through the dispatcher is a separate bounded VM turn. Drain
its microtasks before advancing. A listener failure, unhandled rejection
or deadline withholds the whole frame. Synthetic events can call
listeners but do not change readiness. Retire the retained function
before releasing the VM. No new native binding, grant or IPC operation.

## Scope

The worker already has a complete parsed tree when the first script
runs. Loading describes the script sequence, not incremental HTML
parsing. The timing does not model deferred modules, stylesheets,
remote resources or the window load event. Events stay untrusted.
This adds no document ancestor to element event paths. The picked-file
and compiled fixture callers do not install this readiness driver.

A single event after rendering would miss the initial DOM changes.
A second implementation of listeners would have to duplicate the
rules for removal during dispatch and nested one-shot handlers.
Sharing them costs one set and a retained function for this worker.

See [checks](../verification/script.md#inline-document-readiness) and
[progress](../progress.md#inline-document-readiness).

[ADR 283](283-document-roots.md) adds live document element getters during this setup.

[ADR 285](285-document-delegation.md) includes the one-shot document on the original event path of connected elements.
