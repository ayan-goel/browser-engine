// Observers of changes, size and visibility, and custom elements.
const watchers = new Set();
let delivering = false;
function record(change) {
  for (const w of watchers) {
    const { target, type } = change;
    const wanted = w._targets.find(
      (t) =>
        (t.node === target || (t.options.subtree && t.node.contains(target))) &&
        (type === "childList"
          ? t.options.childList
          : type === "attributes"
            ? (t.options.attributes || t.options.attributeFilter) &&
              (!t.options.attributeFilter ||
                t.options.attributeFilter.includes(change.attributeName))
            : t.options.characterData),
    );
    if (!wanted) continue;
    w._records.push({
      addedNodes: [],
      removedNodes: [],
      previousSibling: null,
      nextSibling: null,
      attributeName: null,
      attributeNamespace: null,
      oldValue: null,
      ...change,
    });
    if (!delivering) {
      delivering = true;
      Promise.resolve().then(deliver);
    }
  }
}
function deliver() {
  delivering = false;
  for (const w of [...watchers]) {
    const list = w.takeRecords();
    if (list.length) guarded(w._call, w, list, w);
  }
}
class MutationObserver {
  constructor(call) {
    this._call = call;
    this._targets = [];
    this._records = [];
  }
  observe(node, options) {
    this._targets = this._targets.filter((t) => t.node !== node);
    if (
      options &&
      options.attributes === undefined &&
      (options.attributeFilter || options.attributeOldValue)
    )
      options = { ...options, attributes: true };
    this._targets.push({ node, options: options || {} });
    watchers.add(this);
  }
  disconnect() {
    watchers.delete(this);
    this._targets = [];
    this._records = [];
  }
  takeRecords() {
    const r = this._records;
    this._records = [];
    return r;
  }
}
function inView(target) {
  const rect = target.getBoundingClientRect();
  return {
    target,
    isIntersecting: true,
    isVisible: true,
    intersectionRatio: 1,
    boundingClientRect: rect,
    intersectionRect: rect,
    rootBounds: new DOMRect(0, 0, view.width, view.height),
    time: clock.now,
  };
}
class IntersectionObserver {
  constructor(call, options = {}) {
    this._call = call;
    this._seen = new Set();
    this.root = options.root || null;
    this.rootMargin = options.rootMargin || "0px";
    this.thresholds = [].concat(options.threshold || 0);
  }
  observe(target) {
    if (this._seen.has(target)) return;
    this._seen.add(target);
    if (this._due) return void this._due.push(target);
    this._due = [target];
    later(() => {
      // All of them count as in view. The first comes last, because a page
      // that marks its current section keeps the last one it hears of.
      const entries = this._due.filter((t) => this._seen.has(t)).reverse();
      this._due = null;
      if (entries.length) guarded(this._call, this, entries.map(inView), this);
    });
  }
  unobserve(target) {
    this._seen.delete(target);
  }
  disconnect() {
    this._seen.clear();
  }
  takeRecords() {
    return [];
  }
}
class ResizeObserver {
  constructor(call) {
    this._call = call;
    this._seen = new Set();
  }
  observe(target) {
    if (this._seen.has(target)) return;
    this._seen.add(target);
    later(() => {
      if (!this._seen.has(target)) return;
      const r = target.getBoundingClientRect(),
        size = [{ inlineSize: r.width, blockSize: r.height }];
      guarded(
        this._call,
        this,
        [
          {
            target,
            contentRect: r,
            borderBoxSize: size,
            contentBoxSize: size,
            devicePixelContentBoxSize: size,
          },
        ],
        this,
      );
    });
  }
  unobserve(target) {
    this._seen.delete(target);
  }
  disconnect() {
    this._seen.clear();
  }
}
class PerformanceObserver {
  observe() {}
  disconnect() {}
  takeRecords() {
    return [];
  }
  static get supportedEntryTypes() {
    return [];
  }
}

const hooked = new Map(),
  promised = new Map(),
  upgrading = [];
function construct(target) {
  if (upgrading.length) {
    const el = upgrading[upgrading.length - 1];
    if (el) {
      upgrading[upgrading.length - 1] = null;
      Object.setPrototypeOf(el, target.prototype);
      return el;
    }
  }
  for (const [name, def] of hooked)
    if (def.Kind === target) {
      const el = make(name, HTML, true);
      Object.setPrototypeOf(el, target.prototype);
      el._up = true;
      return el;
    }
  throw new TypeError("Illegal constructor");
}
function upgrade(el) {
  const def = hooked.get(el.localName) || hooked.get(el._a.get("is"));
  if (!def || el._up) return;
  el._up = true;
  upgrading.push(el);
  try {
    new def.Kind();
  } catch (error) {
    report(error);
  } finally {
    upgrading.pop();
  }
  if (def.changed)
    for (const name of def.watched)
      if (el._a.has(name)) guarded(def.changed, el, name, null, el._a.get(name), null);
}
function connected(node) {
  if (node.nodeType === ELEMENT) {
    if (node.localName === "script") started(node);
    else if (node.localName === "img" || node.localName === "link") arrived(node);
    if (hooked.size && (hooked.has(node.localName) || node._a.has("is"))) {
      upgrade(node);
      if (!node._in) {
        node._in = true;
        if (typeof node.connectedCallback === "function") guarded(node.connectedCallback, node);
      }
    }
    if (node._shadow) for (let n = node._shadow.firstChild; n; n = n.nextSibling) connected(n);
  }
  for (let n = node.firstChild; n;) {
    const next = n.nextSibling;
    connected(n);
    n = next;
  }
}
function disconnected(node) {
  const all = [node];
  walk(node, (n) => all.push(n));
  for (const n of all)
    if (n._in) {
      n._in = false;
      if (typeof n.disconnectedCallback === "function") guarded(n.disconnectedCallback, n);
    }
}
function attributeChanged(el, name, old, value) {
  restyle(el);
  if (watchers.size) record({ type: "attributes", target: el, attributeName: name, oldValue: old });
  if (el._up) {
    const def = hooked.get(el.localName);
    if (def && def.changed && def.watched.includes(name))
      guarded(def.changed, el, name, old, value, null);
  }
  if (name === "src" && el.localName === "script" && el.isConnected) started(el);
  else if ((name === "src" || name === "srcset") && el.localName === "img") arrived(el);
}
const customElements = {
  define(name, Kind, options) {
    if (hooked.has(name))
      wrong(`the name "${name}" has already been used with this registry`, "NotSupportedError");
    hooked.set(name, {
      Kind,
      watched: Kind.observedAttributes || [],
      changed: Kind.prototype.attributeChangedCallback,
    });
    const match =
      options && options.extends ? (n) => n._a.get("is") === name : (n) => n.localName === name;
    for (const el of under(document, match)) connected(el);
    const wait = promised.get(name);
    if (wait) {
      promised.delete(name);
      wait.done(Kind);
    }
  },
  get(name) {
    const d = hooked.get(name);
    return d && d.Kind;
  },
  getName(Kind) {
    for (const [name, d] of hooked) if (d.Kind === Kind) return name;
    return null;
  },
  whenDefined(name) {
    const d = hooked.get(name);
    if (d) return Promise.resolve(d.Kind);
    let wait = promised.get(name);
    if (!wait) {
      wait = {};
      wait.promise = new Promise((done) => {
        wait.done = done;
      });
      promised.set(name, wait);
    }
    return wait.promise;
  },
  upgrade(node) {
    connected(node);
  },
};
