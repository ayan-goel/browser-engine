(api => {
    "use strict";
    const wrappers = new Map();
    const ids = new WeakMap();
    const listeners = new WeakMap();
    const stopped = new WeakSet();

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
        }
        stopPropagation() { stopped.add(this); }
        preventDefault() {
            if (this.cancelable) this.defaultPrevented = true;
        }
    }

    function invoke(node, event, capture, phase) {
        // Stopping propagation skips later invocations. Listeners already
        // in this phase on this node must still run in registration order.
        if (stopped.has(event)) return;
        event.currentTarget = node;
        event.eventPhase = phase;
        for (const listener of [...listeners.get(node)]) {
            if (listener.type === event.type && listener.capture === capture) {
                listener.callback.call(node, event);
            }
        }
    }

    class Element {
        constructor() {
            listeners.set(this, []);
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
            const capture = typeof options === "boolean" ? options : !!options.capture;
            const records = listeners.get(this);
            if (!records.some(r => r.type === type && r.callback === callback && r.capture === capture)) {
                records.push({ type, callback, capture });
            }
        }
        dispatchEvent(event) {
            // Freeze the path before capture. Moving the target cannot
            // redirect this dispatch into a different ancestor chain.
            const path = [];
            for (let p = this.parentElement; p; p = p.parentElement) path.push(p);
            event.target = this;
            try {
                for (let i = path.length - 1; i >= 0; i--) invoke(path[i], event, true, 1);
                invoke(this, event, true, 2);
                invoke(this, event, false, 2);
                if (event.bubbles) for (const p of path) invoke(p, event, false, 3);
                return !event.defaultPrevented;
            } finally {
                // Dispatch ends even if a fixture callback throws.
                stopped.delete(event);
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
    globalThis.document = {
        querySelector: selector => wrap(api.query(selector)),
        getElementById: key => wrap(api.lookup(key)),
        createElement: name => wrap(checked(api.create(name)))
    };
})
