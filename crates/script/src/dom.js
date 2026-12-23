((api, classList) => {
    "use strict";
    const wrappers = new Map();
    const ids = new WeakMap();
    const listeners = new WeakMap();
    const events = new WeakMap();

    function checked(value) {
        if (value === undefined) throw new TypeError("invalid DOM edit");
        return value;
    }

    function wrap(index) {
        if (index === undefined) return null;
        if (!wrappers.has(index)) {
            const node = new Element();
            ids.set(node, index);
            wrappers.set(index, node);
        }
        return wrappers.get(index);
    }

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

    class UIEvent extends Event {
        constructor(type, init) {
            super(type, init ?? {});
            Object.defineProperties(this, {
                detail: { value: init?.detail | 0 },
                view: { value: null }
            });
        }
    }

    class KeyboardEvent extends UIEvent {
        constructor(type, init) {
            super(type, init);
            const { key = "", code = "" } = init ?? {};
            Object.defineProperties(this, {
                key: { value: String(key) },
                code: { value: String(code) },
                location: { value: init?.location >>> 0 },
                altKey: { value: !!init?.altKey },
                ctrlKey: { value: !!init?.ctrlKey },
                metaKey: { value: !!init?.metaKey },
                shiftKey: { value: !!init?.shiftKey },
                repeat: { value: !!init?.repeat },
                isComposing: { value: !!init?.isComposing }
            });
        }
        getModifierState(name) {
            switch (String(name)) {
                case "Alt": return this.altKey;
                case "Control": return this.ctrlKey;
                case "Meta": return this.metaKey;
                case "Shift": return this.shiftKey;
                default: return false;
            }
        }
    }

    class InputEvent extends UIEvent {
        constructor(type, init) {
            super(type, init);
            const { data, inputType = "" } = init ?? {};
            Object.defineProperties(this, {
                data: { value: data == null ? null : String(data) },
                inputType: { value: String(inputType) },
                isComposing: { value: !!init?.isComposing }
            });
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

    class Element {
        constructor() {
            listeners.set(this, new Set());
            Object.defineProperty(this, "classList", { value: classList(this) });
            const node = this;
            Object.defineProperty(this, "style", {
                value: {
                    set backgroundColor(value) {
                        checked(api.background(ids.get(node), value));
                    }
                }
            });
        }
        get firstElementChild() { return wrap(api.edgeChild(ids.get(this), false)); }
        get lastElementChild() { return wrap(api.edgeChild(ids.get(this), true)); }
        get parentElement() { return wrap(api.parent(ids.get(this))); }
        get textContent() { return api.text(ids.get(this)); }
        set textContent(text) { checked(api.replace(ids.get(this), String(text))); }
        get className() { return this.getAttribute("class") ?? ""; }
        set className(value) { this.setAttribute("class", value); }
        hasAttribute(key) { return this.getAttribute(key) !== null; }
        getAttribute(key) { return api.get(ids.get(this), key) ?? null; }
        setAttribute(key, value) { checked(api.set(ids.get(this), key, String(value))); }
        appendChild(child) {
            checked(api.append(ids.get(this), ids.get(child)));
            return child;
        }
        get value() { return checked(api.value(ids.get(this))); }
        set value(text) { checked(api.edit(ids.get(this), String(text))); }
        requestSubmit() {
            const event = new Event("submit", { bubbles: true, cancelable: true });
            if (this.dispatchEvent(event)) checked(api.submit(ids.get(this)));
        }
        remove() { checked(api.remove(ids.get(this))); }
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
            const path = [];
            for (let p = this.parentElement; p; p = p.parentElement) path.push(p);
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

    // Complete reads on a later task. No options, user credentials or
    // network objects cross the in-memory lookup boundary.
    globalThis.fetch = (reference, options) => new Promise((resolve, reject) => {
        if (typeof reference !== "string" || options !== undefined) {
            reject(new TypeError("unsupported request"));
            return;
        }
        setTimeout(() => {
            const content = api.read(reference);
            if (content === undefined) {
                reject(new TypeError("fixture denied"));
                return;
            }
            let consumed = false;
            resolve({
                ok: true, status: 200,
                text() {
                    if (consumed) return Promise.reject(new TypeError("already read"));
                    consumed = true;
                    return Promise.resolve(content);
                }
            });
        }, 0);
    });
    globalThis.Event = Event;
    globalThis.UIEvent = UIEvent;
    globalThis.KeyboardEvent = KeyboardEvent;
    globalThis.InputEvent = InputEvent;
    globalThis.document = {
        querySelector: selector => wrap(api.query(selector)),
        getElementById: key => wrap(api.lookup(key)),
        createElement: name => wrap(checked(api.create(name)))
    };
})
