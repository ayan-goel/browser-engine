// Text, comments, fragments and shadow roots.
class CharacterData extends Node {
  get data() {
    return this._data;
  }
  set data(v) {
    const old = this._data;
    this._data = v === null ? "" : String(v);
    if (watchers.size) record({ type: "characterData", target: this, oldValue: old });
  }
  get nodeValue() {
    return this._data;
  }
  set nodeValue(v) {
    this.data = v;
  }
  get textContent() {
    return this._data;
  }
  set textContent(v) {
    this.data = v;
  }
  get length() {
    return this._data.length;
  }
  appendData(v) {
    this.data += v;
  }
  deleteData(at, count) {
    this.data = this._data.slice(0, at) + this._data.slice(at + count);
  }
  insertData(at, v) {
    this.data = this._data.slice(0, at) + v + this._data.slice(at);
  }
  replaceData(at, count, v) {
    this.data = this._data.slice(0, at) + v + this._data.slice(at + count);
  }
  substringData(at, count) {
    return this._data.substr(at, count);
  }
}
class Text extends CharacterData {
  constructor(data = "") {
    super();
    init(this, TEXT, "#text");
    this._data = String(data);
  }
  get wholeText() {
    return this._data;
  }
  splitText(at) {
    const rest = newText(this._data.slice(at));
    this.data = this._data.slice(0, at);
    if (this.parentNode) insert(this.parentNode, rest, this.nextSibling);
    return rest;
  }
}
class Comment extends CharacterData {
  constructor(data = "") {
    super();
    init(this, COMMENT, "#comment");
    this._data = String(data);
  }
}
class DocumentType extends Node {}
class DocumentFragment extends Node {
  constructor() {
    super();
    init(this, FRAGMENT, "#document-fragment");
  }
  getElementById(id) {
    return byId(this, id);
  }
}
class ShadowRoot extends DocumentFragment {
  get host() {
    return this._host;
  }
  get innerHTML() {
    return inner(this);
  }
  set innerHTML(html) {
    clear(this);
    insert(this, fragment(html), null);
  }
  get adoptedStyleSheets() {
    return this._sheets || (this._sheets = []);
  }
  set adoptedStyleSheets(v) {
    this._sheets = [...v];
  }
  get activeElement() {
    return null;
  }
}
