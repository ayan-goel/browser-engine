// Attributes, class lists and boxes.
class Attr {
  constructor(owner, name, value) {
    this.ownerElement = owner;
    this.name = this.nodeName = this.localName = name;
    this._v = value;
    this.specified = true;
    this.nodeType = 2;
  }
  get value() {
    return this.ownerElement ? (this.ownerElement.getAttribute(this.name) ?? this._v) : this._v;
  }
  set value(v) {
    this._v = String(v);
    if (this.ownerElement) this.ownerElement.setAttribute(this.name, v);
  }
  get nodeValue() {
    return this.value;
  }
}
const hasClass = (el, name) => {
  const text = el._a.get("class");
  if (!text) return false;
  const at = text.indexOf(name);
  return at >= 0 && (text === name || text.split(/\s+/).includes(name));
};

class DOMTokenList {
  constructor(el, name) {
    this._el = el;
    this._name = name;
  }
  get _words() {
    return [...new Set((this._el._a.get(this._name) || "").split(/\s+/).filter(Boolean))];
  }
  _set(words) {
    this._el.setAttribute(this._name, words.join(" "));
  }
  get length() {
    return this._words.length;
  }
  get value() {
    return this._el._a.get(this._name) || "";
  }
  set value(v) {
    this._el.setAttribute(this._name, v);
  }
  item(i) {
    return this._words[i] ?? null;
  }
  contains(word) {
    return this._words.includes(String(word));
  }
  add(...words) {
    const old = this._words,
      next = new Set(old);
    for (const w of words) next.add(String(w));
    if (next.size !== old.length) this._set([...next]);
  }
  remove(...words) {
    const gone = new Set(words.map(String)),
      old = this._words,
      next = old.filter((w) => !gone.has(w));
    if (next.length !== old.length) this._set(next);
  }
  toggle(word, force) {
    const on = force === undefined ? !this.contains(word) : !!force;
    if (on) this.add(word);
    else this.remove(word);
    return on;
  }
  replace(a, b) {
    if (!this.contains(a)) return false;
    this._set(this._words.map((w) => (w === a ? b : w)));
    return true;
  }
  supports() {
    return true;
  }
  forEach(call, self) {
    this._words.forEach((w, i) => call.call(self, w, i, this));
  }
  entries() {
    return this._words.entries();
  }
  keys() {
    return this._words.keys();
  }
  values() {
    return this._words.values();
  }
  [Symbol.iterator]() {
    return this._words[Symbol.iterator]();
  }
  toString() {
    return this.value;
  }
}

const box = () => ({ width: view.width, height: 20 });
class DOMRect {
  constructor(x = 0, y = 0, width = 0, height = 0) {
    Object.assign(this, {
      x,
      y,
      width,
      height,
      left: x,
      top: y,
      right: x + width,
      bottom: y + height,
    });
  }
  toJSON() {
    return { ...this };
  }
}
