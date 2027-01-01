// The document itself.
const jar = new Map();
class Document extends Node {
  constructor() {
    super();
    init(this, DOCUMENT, "#document");
    this._ready = "complete";
  }
  _root(name) {
    const html = this.documentElement;
    for (let n = html && html.firstChild; n; n = n.nextSibling) if (n.localName === name) return n;
    return null;
  }
  get documentElement() {
    let n = this.firstChild;
    while (n && n.nodeType !== ELEMENT) n = n.nextSibling;
    return n;
  }
  get head() {
    return this._root("head");
  }
  get body() {
    return this._root("body");
  }
  set body(v) {
    const old = this.body;
    if (old) old.replaceWith(v);
    else this.documentElement.append(v);
  }
  get doctype() {
    const n = this.firstChild;
    return n && n.nodeType === DOCTYPE ? n : null;
  }
  get title() {
    const t = under(this, (n) => n.localName === "title" && n.namespaceURI === HTML)[0];
    return t ? t.textContent.trim().replace(/\s+/g, " ") : "";
  }
  set title(v) {
    let t = this.querySelector("title");
    if (!t) {
      t = make("title");
      this.head.append(t);
    }
    t.textContent = v;
  }
  get defaultView() {
    return this === document ? window : null;
  }
  get readyState() {
    return this._ready;
  }
  get URL() {
    return page.href;
  }
  get documentURI() {
    return page.href;
  }
  get baseURI() {
    if (this._base === undefined) {
      const b = this.querySelector("base[href]");
      this._base = (b && host.resolve(page.href, b._a.get("href"))) || page.href;
    }
    return this._base;
  }
  get location() {
    return page;
  }
  set location(v) {
    page.assign(v);
  }
  get domain() {
    return page.hostname;
  }
  set domain(v) {}
  get referrer() {
    return "";
  }
  get characterSet() {
    return "UTF-8";
  }
  get charset() {
    return "UTF-8";
  }
  get inputEncoding() {
    return "UTF-8";
  }
  get contentType() {
    return "text/html";
  }
  get compatMode() {
    return this.doctype ? "CSS1Compat" : "BackCompat";
  }
  get cookie() {
    return [...jar].map(([k, v]) => `${k}=${v}`).join("; ");
  }
  // Kept for this page only. Requests never carry it.
  set cookie(v) {
    const [pair, ...rest] = String(v).split(";"),
      at = pair.indexOf("="),
      name = pair.slice(0, at).trim();
    if (rest.some((r) => /^\s*(max-age=(0|-)|expires=.*19[67]\d)/i.test(r))) jar.delete(name);
    else if (at > 0 && jar.size < 100) jar.set(name, pair.slice(at + 1).trim());
  }
  get currentScript() {
    return running;
  }
  get activeElement() {
    return active && active.isConnected ? active : this.body;
  }
  get hidden() {
    return false;
  }
  get visibilityState() {
    return "visible";
  }
  get scripts() {
    return this.getElementsByTagName("script");
  }
  get images() {
    return this.getElementsByTagName("img");
  }
  get forms() {
    return this.getElementsByTagName("form");
  }
  get links() {
    return listOf(
      under(this, (n) => n.localName === "a" && n._a.has("href")),
      HTMLCollection,
    );
  }
  get styleSheets() {
    return under(
      this,
      (n) =>
        n.localName === "style" ||
        (n.localName === "link" && /stylesheet/.test(n._a.get("rel") || "")),
    ).map(sheetOf);
  }
  get adoptedStyleSheets() {
    return this._sheets || (this._sheets = []);
  }
  set adoptedStyleSheets(v) {
    this._sheets = [...v];
  }
  get fonts() {
    return {
      ready: Promise.resolve(),
      load: () => Promise.resolve([]),
      check: () => true,
      add() {},
      addEventListener() {},
      removeEventListener() {},
      forEach() {},
      status: "loaded",
    };
  }
  get scrollingElement() {
    return this.documentElement;
  }
  get fullscreenElement() {
    return null;
  }
  get designMode() {
    return "off";
  }
  get implementation() {
    return {
      hasFeature: () => true,
      createHTMLDocument: (title) => parseDocument(`<!doctype html><title>${title || ""}</title>`),
      createDocument: () => new Document(),
      createDocumentType: () => null,
    };
  }
  createElement(name, options) {
    name = String(name).toLowerCase();
    if (!/^[a-z_][^\s<>/]*$/i.test(name))
      wrong(`The tag name provided ('${name}') is not a valid name.`, "InvalidCharacterError");
    const el = make(name, HTML, !!(options && options.is));
    if (options && options.is) {
      el._a.set("is", options.is);
      upgrade(el);
    }
    return el;
  }
  createElementNS(space, name) {
    name = String(name).replace(/^.*:/, "");
    return make(name, space || HTML);
  }
  createTextNode(data) {
    return newText(data);
  }
  createComment(data) {
    return new Comment(data);
  }
  createDocumentFragment() {
    return new DocumentFragment();
  }
  createAttribute(name) {
    return new Attr(null, String(name).toLowerCase(), "");
  }
  createEvent(name) {
    const Kind = eventKinds[name] || eventKinds[String(name).replace(/s$/, "")] || Event;
    return new Kind("");
  }
  createRange() {
    return new Range();
  }
  createTreeWalker(root, show, filter) {
    return new TreeWalker(root, show, filter);
  }
  createNodeIterator(root, show, filter) {
    return new TreeWalker(root, show, filter);
  }
  importNode(node, deep) {
    return copy(node, !!deep);
  }
  adoptNode(node) {
    if (node.parentNode) detach(node);
    return node;
  }
  getElementById(id) {
    return byId(this, id);
  }
  getElementsByName(name) {
    return listOf(under(this, (n) => n._a.get("name") === name));
  }
  elementFromPoint() {
    return this.body;
  }
  elementsFromPoint() {
    return [this.body];
  }
  hasFocus() {
    return true;
  }
  getSelection() {
    return selection;
  }
  execCommand() {
    return false;
  }
  exitFullscreen() {
    return Promise.resolve();
  }
  write(...parts) {
    const text = parts.join("");
    if (running && running.parentNode) {
      const p = running.parentNode,
        next = running.nextSibling;
      insert(p, fragment(text, p), next);
    }
  }
  writeln(...parts) {
    this.write(...parts, "\n");
  }
  open() {
    return this;
  }
  close() {}
}
