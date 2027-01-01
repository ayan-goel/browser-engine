// What every element can do.
class Element extends Node {
  get tagName() {
    return this.nodeName;
  }
  get attributes() {
    const list = [...this._a].map(([k, v]) => new Attr(this, k, v));
    for (const a of list) if (!(a.name in list)) Object.defineProperty(list, a.name, { value: a });
    list.getNamedItem = (name) => list.find((a) => a.name === name) || null;
    list.item = (i) => list[i] || null;
    list.setNamedItem = (a) => this.setAttribute(a.name, a.value);
    list.removeNamedItem = (name) => this.removeAttribute(name);
    return list;
  }
  _key(name) {
    name = String(name);
    return this.namespaceURI === HTML ? name.toLowerCase() : name;
  }
  getAttribute(name) {
    const v = this._a.get(this._key(name));
    return v === undefined ? null : v;
  }
  hasAttribute(name) {
    return this._a.has(this._key(name));
  }
  hasAttributes() {
    return this._a.size > 0;
  }
  getAttributeNames() {
    return [...this._a.keys()];
  }
  getAttributeNode(name) {
    return this.hasAttribute(name)
      ? new Attr(this, this._key(name), this.getAttribute(name))
      : null;
  }
  setAttributeNode(attr) {
    this.setAttribute(attr.name, attr.value);
    attr.ownerElement = this;
  }
  setAttribute(name, value) {
    name = this._key(name);
    if (!name || /[\s"'<>/=]/.test(name))
      wrong(`'${name}' is not a valid attribute name.`, "InvalidCharacterError");
    value = String(value);
    const old = this._a.get(name);
    this._a.set(name, value);
    if (name === "style" && !this._writing) this._css = null;
    attributeChanged(this, name, old === undefined ? null : old, value);
  }
  removeAttribute(name) {
    name = this._key(name);
    const old = this._a.get(name);
    if (old === undefined) return;
    this._a.delete(name);
    if (name === "style") this._css = null;
    attributeChanged(this, name, old, null);
  }
  toggleAttribute(name, force) {
    const on = force === undefined ? !this.hasAttribute(name) : !!force;
    if (on) {
      if (!this.hasAttribute(name)) this.setAttribute(name, "");
    } else this.removeAttribute(name);
    return on;
  }
  getAttributeNS(_, name) {
    return this.getAttribute(name);
  }
  setAttributeNS(_, name, value) {
    this.setAttribute(String(name).replace(/^xlink:/, "xlink:"), value);
  }
  removeAttributeNS(_, name) {
    this.removeAttribute(name);
  }
  hasAttributeNS(_, name) {
    return this.hasAttribute(name);
  }
  get id() {
    return this._a.get("id") || "";
  }
  set id(v) {
    this.setAttribute("id", v);
  }
  get className() {
    return this._a.get("class") || "";
  }
  set className(v) {
    this.setAttribute("class", v);
  }
  get classList() {
    return this._classes || (this._classes = new DOMTokenList(this, "class"));
  }
  set classList(v) {
    this.className = v;
  }
  get part() {
    return new DOMTokenList(this, "part");
  }
  get slot() {
    return this.getAttribute("slot") || "";
  }
  set slot(v) {
    this.setAttribute("slot", v);
  }
  get innerHTML() {
    return inner(this);
  }
  set innerHTML(html) {
    const into = this._content || this;
    clear(into);
    html = html === null ? "" : String(html);
    if (!html) return;
    if (this.localName === "style" || this.localName === "script")
      insert(into, newText(html), null);
    else insert(into, fragment(html, this), null);
  }
  get outerHTML() {
    return serialize(this);
  }
  set outerHTML(html) {
    this.replaceWith(...fragment(html, this.parentNode).childNodes);
  }
  insertAdjacentHTML(where, html) {
    this.insertAdjacentElement(
      where,
      fragment(
        html,
        /^(before|after)(begin|end)$/i.test(where) && /begin|end/i.test(where.slice(-5))
          ? this
          : this.parentNode,
      ),
    );
  }
  insertAdjacentText(where, text) {
    this.insertAdjacentElement(where, newText(text));
  }
  insertAdjacentElement(where, node) {
    switch (String(where).toLowerCase()) {
      case "beforebegin":
        if (this.parentNode) insert(this.parentNode, node, this);
        break;
      case "afterbegin":
        insert(this, node, this.firstChild);
        break;
      case "beforeend":
        insert(this, node, null);
        break;
      case "afterend":
        if (this.parentNode) insert(this.parentNode, node, this.nextSibling);
        break;
      default:
        wrong(
          "The value provided is not one of 'beforebegin', 'afterbegin', 'beforeend', or 'afterend'.",
          "SyntaxError",
        );
    }
    return node;
  }
  matches(selector) {
    return matches(this, selector);
  }
  webkitMatchesSelector(selector) {
    return matches(this, selector);
  }
  closest(selector) {
    for (let n = this; n && n.nodeType === ELEMENT; n = n.parentNode)
      if (matches(n, selector)) return n;
    return null;
  }
  get shadowRoot() {
    return this._shadow && this._shadow.mode === "open" ? this._shadow : null;
  }
  attachShadow(options) {
    if (this._shadow) {
      if (!this._declared)
        wrong(
          "Shadow root cannot be created on a host which already hosts a shadow tree.",
          "NotSupportedError",
        );
      this._declared = false;
      clear(this._shadow);
      return this._shadow;
    }
    const root = new ShadowRoot();
    root._host = this;
    root.mode = (options && options.mode) || "open";
    return (this._shadow = root);
  }
  // No layout runs here. What shows is as wide as the window and in view,
  // which makes pages load what they would load on scrolling.
  getBoundingClientRect() {
    const { width, height } = isShown(this) ? box() : { width: 0, height: 0 };
    // Later siblings stand lower, still in view. A page that marks its
    // current section would mark the last one if all began at the top.
    let top = 0;
    if (height) for (let n = this; top < 2 && (n = n.previousElementSibling);) top++;
    return new DOMRect(0, top * view.height * 0.4, width, height);
  }
  getClientRects() {
    return isShown(this) ? [this.getBoundingClientRect()] : [];
  }
  get clientWidth() {
    return isShown(this) ? view.width : 0;
  }
  get clientHeight() {
    return this === document.documentElement || this === document.body
      ? view.height
      : isShown(this)
        ? 20
        : 0;
  }
  get clientTop() {
    return 0;
  }
  get clientLeft() {
    return 0;
  }
  get scrollWidth() {
    return this.clientWidth;
  }
  get scrollHeight() {
    return this === document.documentElement || this === document.body
      ? view.height * 3
      : this.clientHeight;
  }
  get scrollTop() {
    return this._top || 0;
  }
  set scrollTop(v) {
    this._top = 0;
  }
  get scrollLeft() {
    return 0;
  }
  set scrollLeft(v) {}
  scrollIntoView() {}
  scrollTo() {}
  scrollBy() {}
  scroll() {}
  setPointerCapture() {}
  releasePointerCapture() {}
  hasPointerCapture() {
    return false;
  }
  requestFullscreen() {
    return Promise.reject(new TypeError("Fullscreen is not available"));
  }
  animate() {
    const a = {
      finished: Promise.resolve(),
      cancel() {},
      play() {},
      pause() {},
      finish() {},
      addEventListener() {},
      removeEventListener() {},
      playState: "finished",
    };
    later(() => a.onfinish && guarded(a.onfinish, a, new Event("finish")));
    return a;
  }
  getAnimations() {
    return [];
  }
  checkVisibility() {
    return this.isConnected;
  }
  computedStyleMap() {
    return new Map();
  }
}
