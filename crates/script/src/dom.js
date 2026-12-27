((api, classList, dataset, dispatch, membership) => {
    "use strict";
    const wrappers = new Map();
    const ids = new WeakMap();
    let documentEvents = false;
    const { Event, Target, attach } = dispatch(node => {
        if (node === page) return [];
        const path = [];
        for (const index of api.eventPath(indexOfElement(node))) {
            if (index !== undefined) path.push(wrap(index));
            else if (documentEvents) path.push(page);
        }
        return path;
    });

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

    function query(root, selector, all) {
        if (selector === undefined) throw new TypeError("missing selector");
        const matches = api.query(root, String(selector), all);
        if (!all) return wrap(matches[0]);
        const nodes = matches.map(wrap);
        Object.defineProperty(nodes, "item", {
            value(index) { return nodes[index >>> 0] ?? null; }
        });
        return Object.freeze(nodes);
    }

    function indexOfElement(node) {
        return checked(ids.get(node));
    }

    function nearest(node, selector, ancestors) {
        if (selector === undefined) throw new TypeError("missing selector");
        return wrap(api.nearest(indexOfElement(node), String(selector), ancestors));
    }

    // Reflect the keyword without adding a find or reveal operation.
    // The painter continues to suppress all present hidden attributes.
    function untilFound(value) {
        return typeof value === "string" && value.toLowerCase() === "until-found";
    }

    class Element extends Target {
        constructor() {
            super();
            Object.defineProperty(this, "classList", {
                value: classList(api, () => indexOfElement(this))
            });
            Object.defineProperty(this, "dataset", {
                value: dataset(api, () => indexOfElement(this))
            });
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
        get id() { return api.get(indexOfElement(this), "id") ?? ""; }
        set id(value) { api.set(indexOfElement(this), "id", `${value}`); }
        get hidden() {
            const value = api.get(indexOfElement(this), "hidden");
            return untilFound(value) ? "until-found" : value !== undefined;
        }
        set hidden(value) {
            const id = indexOfElement(this);
            if (!value) api.set(id, "hidden", undefined);
            else api.set(id, "hidden", untilFound(value) ? "until-found" : "");
        }
        get className() { return this.getAttribute("class") ?? ""; }
        set className(value) { this.setAttribute("class", value); }
        hasAttribute(key) { return this.getAttribute(key) !== null; }
        getAttribute(key) { return api.get(indexOfElement(this), String(key)) ?? null; }
        setAttribute(key, value) { api.set(indexOfElement(this), String(key), String(value)); }
        removeAttribute(key) {
            if (!arguments.length) throw new TypeError("missing attribute name");
            const id = indexOfElement(this), name = String(key);
            if (api.get(id, name) !== undefined) api.set(id, name, undefined);
        }
        toggleAttribute(key, force) {
            if (!arguments.length) throw new TypeError("missing attribute name");
            // Name conversion can edit this element. Resolve presence
            // only afterward, inside the native mutation.
            return api.toggle(indexOfElement(this), String(key),
                force === undefined ? undefined : !!force);
        }
        matches(selector) { return nearest(this, selector, false) !== null; }
        closest(selector) { return nearest(this, selector, true); }
        querySelector(selector) { return query(indexOfElement(this), selector, false); }
        querySelectorAll(selector) { return query(indexOfElement(this), selector, true); }
        appendChild(child) {
            api.append(indexOfElement(this), [indexOfElement(child)]);
            return child;
        }
        append(...children) {
            api.append(indexOfElement(this), children.map(indexOfElement));
        }
        get value() { return checked(api.value(ids.get(this))); }
        set value(text) { checked(api.edit(ids.get(this), String(text))); }
        requestSubmit() {
            const event = new Event("submit", { bubbles: true, cancelable: true });
            if (this.dispatchEvent(event)) checked(api.submit(ids.get(this)));
        }
        remove() { checked(api.remove(ids.get(this))); }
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
    if (!api.read) {
        delete globalThis.fetch;
        delete Element.prototype.requestSubmit;
    }
    // Only native code holds this object. It never reaches a page script.
    api.wrap = wrap;
    globalThis.Event = Event;
    const page = {
        querySelector(selector) {
            if (this !== page) throw new TypeError("expected document");
            return query(null, selector, false);
        },
        querySelectorAll(selector) {
            if (this !== page) throw new TypeError("expected document");
            return query(null, selector, true);
        },
        getElementById: key => wrap(api.lookup(key)),
        createElement: name => wrap(api.create(name))
    };
    // Only the one-shot worker requests this before page code. Keep the
    // state transition and bound dispatch on the private side of the API.
    api.documentEvents = () => {
        documentEvents = true;
        const fire = attach(page);
        let state = "loading";
        Object.defineProperties(page, {
            readyState: { get: () => state, enumerable: true },
            documentElement: { get: () => wrap(api.documentNode("html")), enumerable: true },
            head: { get: () => wrap(api.documentNode("head")), enumerable: true },
            body: { get: () => wrap(api.documentNode("body")), enumerable: true }
        });
        return next => {
            if (next === "DOMContentLoaded") {
                fire(new Event(next, { bubbles: true }));
            } else {
                state = next;
                fire(new Event("readystatechange"));
            }
        };
    };
    membership(api, Element.prototype, page, indexOfElement, checked);
    globalThis.document = page;
})
