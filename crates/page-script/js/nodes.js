// The tree. Siblings are linked, and list views are rebuilt after a change.
const ELEMENT = 1,
  TEXT = 3,
  COMMENT = 8,
  DOCUMENT = 9,
  DOCTYPE = 10,
  FRAGMENT = 11;
const HTML = "http://www.w3.org/1999/xhtml",
  SVG = "http://www.w3.org/2000/svg";

class DOMException extends Error {
  constructor(message = "", name = "Error") {
    super(message);
    Object.defineProperty(this, "name", { value: name });
  }
}
const wrong = (message, name) => {
  throw new DOMException(message, name);
};

class NodeList extends Array {
  static get [Symbol.species]() {
    return Array;
  }
  item(i) {
    return this[i] || null;
  }
  namedItem(name) {
    return this.find((n) => n.id === name || n.getAttribute("name") === name) || null;
  }
}
class HTMLCollection extends NodeList {}
function listOf(nodes, Kind = NodeList) {
  const list = new Kind();
  for (const node of nodes) list.push(node);
  return list;
}

class Node extends EventTarget {
  get nodeValue() {
    return null;
  }
  set nodeValue(v) {}
  get childNodes() {
    if (!this._list) {
      const list = new NodeList();
      for (let n = this.firstChild; n; n = n.nextSibling) list.push(n);
      this._list = list;
    }
    return this._list;
  }
  get children() {
    if (!this._kids) {
      const list = new HTMLCollection();
      for (let n = this.firstChild; n; n = n.nextSibling) if (n.nodeType === ELEMENT) list.push(n);
      this._kids = list;
    }
    return this._kids;
  }
  get firstElementChild() {
    let n = this.firstChild;
    while (n && n.nodeType !== ELEMENT) n = n.nextSibling;
    return n;
  }
  get lastElementChild() {
    let n = this.lastChild;
    while (n && n.nodeType !== ELEMENT) n = n.previousSibling;
    return n;
  }
  get nextElementSibling() {
    let n = this.nextSibling;
    while (n && n.nodeType !== ELEMENT) n = n.nextSibling;
    return n;
  }
  get previousElementSibling() {
    let n = this.previousSibling;
    while (n && n.nodeType !== ELEMENT) n = n.previousSibling;
    return n;
  }
  get childElementCount() {
    return this.children.length;
  }
  get parentElement() {
    const p = this.parentNode;
    return p && p.nodeType === ELEMENT ? p : null;
  }
  get ownerDocument() {
    return this.nodeType === DOCUMENT ? null : this._doc || document;
  }
  get baseURI() {
    return document.baseURI;
  }
  get isConnected() {
    const root = this.getRootNode({ composed: true });
    return root.nodeType === DOCUMENT;
  }
  getRootNode(options) {
    let n = this;
    for (;;) {
      if (n.parentNode) n = n.parentNode;
      else if (n._host && options && options.composed) n = n._host;
      else return n;
    }
  }
  hasChildNodes() {
    return !!this.firstChild;
  }
  contains(other) {
    for (let n = other; n; n = n.parentNode) if (n === this) return true;
    return false;
  }
  get textContent() {
    let out = "";
    walk(this, (n) => {
      if (n.nodeType === TEXT) out += n.data;
    });
    return out;
  }
  set textContent(text) {
    clear(this);
    if (text !== null && text !== undefined && text !== "") insert(this, newText(text), null);
  }
  appendChild(node) {
    insert(this, node, null);
    return node;
  }
  insertBefore(node, before) {
    if (before && before.parentNode !== this)
      wrong(
        "The node before which the new node is to be inserted is not a child of this node.",
        "NotFoundError",
      );
    insert(this, node, before || null);
    return node;
  }
  removeChild(node) {
    if (!node || node.parentNode !== this)
      wrong("The node to be removed is not a child of this node.", "NotFoundError");
    detach(node);
    return node;
  }
  replaceChild(node, old) {
    if (!old || old.parentNode !== this)
      wrong("The node to be replaced is not a child of this node.", "NotFoundError");
    if (node === old) return old;
    const next = old.nextSibling === node ? node.nextSibling : old.nextSibling;
    detach(old);
    insert(this, node, next);
    return old;
  }
  remove() {
    if (this.parentNode) detach(this);
  }
  append(...nodes) {
    for (const n of nodes) insert(this, asNode(n), null);
  }
  prepend(...nodes) {
    const first = this.firstChild;
    for (const n of nodes) insert(this, asNode(n), first);
  }
  before(...nodes) {
    const p = this.parentNode;
    if (p) for (const n of nodes) insert(p, asNode(n), this);
  }
  after(...nodes) {
    const p = this.parentNode,
      next = this.nextSibling;
    if (p) for (const n of nodes) insert(p, asNode(n), next);
  }
  replaceWith(...nodes) {
    const p = this.parentNode;
    if (!p) return;
    const next = this.nextSibling;
    detach(this);
    for (const n of nodes) insert(p, asNode(n), next && next.parentNode === p ? next : null);
  }
  replaceChildren(...nodes) {
    clear(this);
    this.append(...nodes);
  }
  normalize() {
    for (let n = this.firstChild; n;) {
      const next = n.nextSibling;
      if (n.nodeType === TEXT) {
        if (!n.data) detach(n);
        else if (next && next.nodeType === TEXT) {
          n.data += next.data;
          detach(next);
          continue;
        }
      } else n.normalize();
      n = next;
    }
  }
  cloneNode(deep) {
    return copy(this, !!deep);
  }
  isSameNode(other) {
    return this === other;
  }
  isEqualNode(other) {
    return !!other && this.nodeType === other.nodeType && serialize(this) === serialize(other);
  }
  compareDocumentPosition(other) {
    if (this === other) return 0;
    if (this.contains(other)) return 20;
    if (other.contains(this)) return 10;
    const up = (n) => {
      const out = [];
      for (; n; n = n.parentNode) out.unshift(n);
      return out;
    };
    const a = up(this),
      b = up(other);
    if (a[0] !== b[0]) return 35;
    let i = 0;
    while (a[i] === b[i]) i++;
    for (let n = a[i]; n; n = n.nextSibling) if (n === b[i]) return 4;
    return 2;
  }
  getElementsByTagName(name) {
    name = String(name).toLowerCase();
    return listOf(
      under(this, (n) => name === "*" || n.localName.toLowerCase() === name),
      HTMLCollection,
    );
  }
  getElementsByTagNameNS(_, name) {
    return this.getElementsByTagName(name);
  }
  getElementsByClassName(names) {
    const wanted = String(names).split(/\s+/).filter(Boolean);
    return listOf(
      under(this, (n) => wanted.every((c) => hasClass(n, c))),
      HTMLCollection,
    );
  }
  querySelector(selector) {
    return select(this, selector, true)[0] || null;
  }
  querySelectorAll(selector) {
    return listOf(select(this, selector, false));
  }
  lookupNamespaceURI() {
    return null;
  }
}
Object.entries({
  ELEMENT_NODE: 1,
  ATTRIBUTE_NODE: 2,
  TEXT_NODE: 3,
  CDATA_SECTION_NODE: 4,
  PROCESSING_INSTRUCTION_NODE: 7,
  COMMENT_NODE: 8,
  DOCUMENT_NODE: 9,
  DOCUMENT_TYPE_NODE: 10,
  DOCUMENT_FRAGMENT_NODE: 11,
  DOCUMENT_POSITION_DISCONNECTED: 1,
  DOCUMENT_POSITION_PRECEDING: 2,
  DOCUMENT_POSITION_FOLLOWING: 4,
  DOCUMENT_POSITION_CONTAINS: 8,
  DOCUMENT_POSITION_CONTAINED_BY: 16,
}).forEach(([key, value]) => {
  Node[key] = value;
  Node.prototype[key] = value;
});
