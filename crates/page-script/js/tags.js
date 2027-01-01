// Elements by name, with the properties that only some of them have.
const kinds = {};
const tags = new Map();
function kind(names, title, members = {}, parent = HTMLElement) {
  const Kind = { [title]: class extends parent {} }[title];
  Object.defineProperties(Kind.prototype, Object.getOwnPropertyDescriptors(members));
  kinds[title] = Kind;
  for (const name of names) tags.set(name, Kind);
  return Kind;
}
function reflect(Kind, texts, flags = [], numbers = []) {
  const define = (key, get, set) =>
    Object.defineProperty(Kind.prototype, key, { get, set, configurable: true, enumerable: true });
  for (const item of texts) {
    const [key, name = key.toLowerCase()] = item.split(":");
    define(
      key,
      function () {
        return this._a.get(name) || "";
      },
      function (v) {
        this.setAttribute(name, v);
      },
    );
  }
  for (const key of flags) {
    const name = key.toLowerCase();
    define(
      key,
      function () {
        return this._a.has(name);
      },
      function (v) {
        this.toggleAttribute(name, !!v);
      },
    );
  }
  for (const key of numbers) {
    const name = key.toLowerCase();
    define(
      key,
      function () {
        return parseInt(this._a.get(name), 10) || (key === "tabIndex" ? -1 : 0);
      },
      function (v) {
        this.setAttribute(name, v);
      },
    );
  }
}
function links(Kind, ...names) {
  for (const key of names)
    Object.defineProperty(Kind.prototype, key, {
      get() {
        const v = this._a.get(key.toLowerCase());
        return v === undefined ? "" : (host.resolve(document.baseURI, v) ?? v);
      },
      set(v) {
        this.setAttribute(key.toLowerCase(), v);
      },
      configurable: true,
      enumerable: true,
    });
}
reflect(
  HTMLElement,
  ["title", "lang", "dir", "role", "accessKey", "nonce"],
  ["hidden", "inert", "draggable", "autofocus"],
  ["tabIndex"],
);
for (const name of [
  "label",
  "hidden",
  "expanded",
  "selected",
  "checked",
  "controls",
  "current",
  "live",
  "disabled",
  "modal",
])
  reflect(Element, [`aria${name[0].toUpperCase()}${name.slice(1)}:aria-${name}`]);

const place_ = {
  toString() {
    return this.href;
  },
};
for (const part of ["protocol", "host", "hostname", "port", "pathname", "search", "hash", "origin"])
  Object.defineProperty(place_, part, {
    get() {
      try {
        return new URL(this.href)[part];
      } catch {
        return "";
      }
    },
    set(v) {
      try {
        const u = new URL(this.href);
        u[part] = v;
        this.href = u.href;
      } catch {}
    },
    enumerable: true,
    configurable: true,
  });
const Anchor = kind(["a"], "HTMLAnchorElement", place_);
links(Anchor, "href");
reflect(Anchor, ["target", "rel", "download", "type", "hreflang"]);
Object.defineProperty(Anchor.prototype, "relList", {
  get() {
    return new DOMTokenList(this, "rel");
  },
});
Object.defineProperty(Anchor.prototype, "text", {
  get() {
    return this.textContent;
  },
  set(v) {
    this.textContent = v;
  },
});
const Area = kind(["area"], "HTMLAreaElement", place_);
links(Area, "href");

const Image_ = kind(["img"], "HTMLImageElement", {
  get complete() {
    return true;
  },
  get naturalWidth() {
    return 300;
  },
  get naturalHeight() {
    return 200;
  },
  get width() {
    return parseInt(this._a.get("width"), 10) || 300;
  },
  set width(v) {
    this.setAttribute("width", v);
  },
  get height() {
    return parseInt(this._a.get("height"), 10) || 200;
  },
  set height(v) {
    this.setAttribute("height", v);
  },
  get currentSrc() {
    return this.src;
  },
  decode() {
    return Promise.resolve();
  },
});
links(Image_, "src");
reflect(Image_, [
  "alt",
  "srcset",
  "sizes",
  "loading",
  "decoding",
  "crossOrigin",
  "fetchPriority",
  "useMap",
  "referrerPolicy",
]);
function Image(width, height) {
  const el = make("img");
  if (width) el.width = width;
  if (height) el.height = height;
  return el;
}
Image.prototype = Image_.prototype;

const Script = kind(["script"], "HTMLScriptElement", {
  get text() {
    return this.textContent;
  },
  set text(v) {
    this.textContent = v;
  },
  get async() {
    return this._async ?? this._a.has("async");
  },
  set async(v) {
    this._async = !!v;
    this.toggleAttribute("async", !!v);
  },
});
links(Script, "src");
reflect(
  Script,
  ["type", "charset", "crossOrigin", "integrity", "referrerPolicy", "fetchPriority"],
  ["defer", "noModule"],
);
Script.supports = (type) => type === "classic" || type === "module";
const Link = kind(["link"], "HTMLLinkElement", {
  get sheet() {
    return /stylesheet/.test(this.rel) ? sheetOf(this) : null;
  },
  get relList() {
    return new DOMTokenList(this, "rel");
  },
});
links(Link, "href");
reflect(
  Link,
  ["rel", "type", "media", "as", "crossOrigin", "integrity", "hreflang", "fetchPriority"],
  ["disabled"],
);
const Style = kind(["style"], "HTMLStyleElement", {
  get sheet() {
    return sheetOf(this);
  },
  get styleSheet() {
    return undefined;
  },
});
reflect(Style, ["type", "media"], ["disabled"]);
const Meta = kind(["meta"], "HTMLMetaElement");
reflect(Meta, ["name", "content", "httpEquiv:http-equiv", "media"]);
const Base = kind(["base"], "HTMLBaseElement");
links(Base, "href");
const Template = kind(["template"], "HTMLTemplateElement", {
  get content() {
    return this._content;
  },
});
const Slot = kind(["slot"], "HTMLSlotElement", {
  assignedNodes() {
    const host = this.getRootNode()._host;
    return host
      ? [...host.childNodes].filter((n) => ((n._a && n._a.get("slot")) || "") === this.name)
      : [];
  },
  assignedElements() {
    return this.assignedNodes().filter((n) => n.nodeType === ELEMENT);
  },
});
reflect(Slot, ["name"]);
