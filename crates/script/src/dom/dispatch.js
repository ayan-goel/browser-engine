(ancestors => {
    "use strict";
    const listeners = new WeakMap();
    const events = new WeakMap();

    class Event {
        constructor(type, { bubbles = false, cancelable = false } = {}) {
            Object.assign(this, { type, bubbles, cancelable, defaultPrevented: false,
                target: null, currentTarget: null, eventPhase: 0 });
            // No constructor or fixture action represents trusted hardware input.
            Object.defineProperty(this, "isTrusted", { value: false });
            events.set(this, { active: false, stopped: false, immediate: false });
        }
        stopPropagation() { events.get(this).stopped = true; }
        stopImmediatePropagation() {
            const state = events.get(this);
            state.stopped = state.immediate = true;
        }
        preventDefault() {
            if (this.cancelable) this.defaultPrevented = true;
        }
    }

    function find(records, type, callback, capture) {
        for (const record of records) {
            if (record.type === type && record.callback === callback
                && record.capture === capture) return record;
        }
    }

    function captures(options) {
        return typeof options === "boolean" ? options : !!options?.capture;
    }

    function invoke(node, event, capture, phase) {
        const state = events.get(event);
        if (state.stopped) return;
        event.currentTarget = node;
        event.eventPhase = phase;
        const records = listeners.get(node);
        // Snapshot this invocation only. A removed record stays in the
        // snapshot, but re-registering the callback creates a distinct record.
        for (const record of [...records]) {
            if (state.immediate) break;
            if (!records.has(record) || record.type !== event.type || record.capture !== capture) {
                continue;
            }
            // Nested dispatch must already see a one-shot listener as spent.
            if (record.once) records.delete(record);
            record.callback.call(node, event);
        }
    }

    class Target {
        constructor() { listeners.set(this, new Set()); }
        addEventListener(type, callback, options = false) {
            if (callback == null) return;
            if (typeof callback !== "function") throw new TypeError("expected function");
            const capture = captures(options);
            const once = !!options?.once;
            const records = listeners.get(this);
            if (!find(records, type, callback, capture)) {
                records.add({ type, callback, capture, once });
            }
        }
        removeEventListener(type, callback, options = false) {
            const records = listeners.get(this);
            records.delete(find(records, type, callback, captures(options)));
        }
        dispatchEvent(event) {
            const state = events.get(event);
            if (!state) throw new TypeError("expected Event");
            if (state.active) {
                const error = new Error("event already dispatching");
                error.name = "InvalidStateError";
                throw error;
            }
            // Freeze the path before capture. Moving the target cannot
            // redirect this dispatch into a different ancestor chain.
            const path = ancestors(this);
            state.active = true;
            try {
                event.target = this;
                for (let i = path.length - 1; i >= 0; i--) invoke(path[i], event, true, 1);
                invoke(this, event, true, 2);
                invoke(this, event, false, 2);
                if (event.bubbles) for (const p of path) invoke(p, event, false, 3);
                return !event.defaultPrevented;
            } finally {
                // A throwing callback ends this dispatch. Cancellation still
                // belongs to the event if a subsequent dispatch reuses it.
                state.active = state.stopped = state.immediate = false;
                event.currentTarget = null;
                event.eventPhase = 0;
            }
        }
    }

    function attach(node) {
        listeners.set(node, new Set());
        const { addEventListener, removeEventListener, dispatchEvent } = Target.prototype;
        Object.assign(node, { addEventListener, removeEventListener, dispatchEvent });
        return dispatchEvent.bind(node);
    }
    return { Event, Target, attach };
})
