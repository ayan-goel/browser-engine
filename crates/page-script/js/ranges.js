// Walkers, ranges and the selection, as far as libraries use them.
function parseDocument(html) {
  const d = new Document();
  grow(host.parse(String(html), true), d);
  return d;
}
class XMLSerializer {
  serializeToString(node) {
    return serialize(node);
  }
}
class DOMParser {
  parseFromString(text) {
    return parseDocument(text);
  }
}
const NodeFilter = {
  FILTER_ACCEPT: 1,
  FILTER_REJECT: 2,
  FILTER_SKIP: 3,
  SHOW_ALL: 0xffffffff,
  SHOW_ELEMENT: 1,
  SHOW_TEXT: 4,
  SHOW_COMMENT: 128,
};
class TreeWalker {
  constructor(root, show = 0xffffffff, filter = null) {
    this.root = this.currentNode = root;
    this.whatToShow = show;
    this.filter = filter;
  }
  _takes(n) {
    if (!((this.whatToShow >>> (n.nodeType - 1)) & 1)) return 3;
    const f = this.filter;
    return f ? (typeof f === "function" ? f(n) : f.acceptNode(n)) : 1;
  }
  nextNode() {
    let n = this.currentNode,
      skip = false;
    for (;;) {
      if (!skip && n.firstChild) n = n.firstChild;
      else {
        while (n !== this.root && !n.nextSibling) n = n.parentNode;
        if (n === this.root || !n) return null;
        n = n.nextSibling;
      }
      const verdict = this._takes(n);
      if (verdict === 1) return (this.currentNode = n);
      skip = verdict === 2;
    }
  }
  previousNode() {
    let found = null;
    const end = this.currentNode;
    const w = new TreeWalker(this.root, this.whatToShow, this.filter);
    for (let n; (n = w.nextNode()) && n !== end;) found = n;
    if (found) this.currentNode = found;
    return found;
  }
  parentNode() {
    for (let n = this.currentNode; n && n !== this.root;) {
      n = n.parentNode;
      if (n && this._takes(n) === 1) return (this.currentNode = n);
    }
    return null;
  }
  firstChild() {
    for (let n = this.currentNode.firstChild; n; n = n.nextSibling)
      if (this._takes(n) === 1) return (this.currentNode = n);
    return null;
  }
  nextSibling() {
    for (let n = this.currentNode.nextSibling; n; n = n.nextSibling)
      if (this._takes(n) === 1) return (this.currentNode = n);
    return null;
  }
  detach() {}
}
class Range {
  constructor() {
    this.startContainer = this.endContainer = document;
    this.startOffset = this.endOffset = 0;
    this.collapsed = true;
  }
  setStart(n, o) {
    this.startContainer = n;
    this.startOffset = o;
  }
  setEnd(n, o) {
    this.endContainer = n;
    this.endOffset = o;
  }
  setStartBefore(n) {
    this._from = n;
  }
  setStartAfter(n) {
    this._from = n.nextSibling;
  }
  setEndBefore(n) {
    this._to = n;
  }
  setEndAfter(n) {
    this._to = n.nextSibling;
  }
  selectNode(n) {
    this.startContainer = this.endContainer = n.parentNode;
  }
  selectNodeContents(n) {
    this.startContainer = this.endContainer = n;
  }
  createContextualFragment(html) {
    const c = this.startContainer;
    return fragment(html, c && c.nodeType === ELEMENT ? c : null);
  }
  deleteContents() {
    for (let n = this._from; n && n !== this._to;) {
      const next = n.nextSibling;
      detach(n);
      n = next;
    }
  }
  get commonAncestorContainer() {
    return this.startContainer;
  }
  getBoundingClientRect() {
    return new DOMRect();
  }
  getClientRects() {
    return [];
  }
  cloneRange() {
    return Object.assign(new Range(), this);
  }
  collapse() {}
  insertNode(n) {
    insert(this.startContainer, n, null);
  }
  toString() {
    return "";
  }
}
const selection = {
  rangeCount: 0,
  isCollapsed: true,
  anchorNode: null,
  focusNode: null,
  type: "None",
  removeAllRanges() {},
  addRange() {},
  getRangeAt() {
    return new Range();
  },
  toString() {
    return "";
  },
  collapse() {},
};
