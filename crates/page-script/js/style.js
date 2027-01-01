// Inline styles, data attributes and the style of an element.
const dashed = (name) =>
  name.startsWith("--")
    ? name
    : name === "cssFloat"
      ? "float"
      : name.replace(/[A-Z]/g, (c) => "-" + c.toLowerCase()).replace(/^(webkit|moz|ms)-/, "-$1-");

function declarations(text) {
  const out = new Map();
  let depth = 0,
    quote = "",
    start = 0;
  const add = (part) => {
    const at = part.indexOf(":");
    if (at < 1) return;
    let name = part.slice(0, at).trim(),
      value = part.slice(at + 1).trim();
    if (!name.startsWith("--")) name = name.toLowerCase();
    if (value) out.set(name, value);
  };
  for (let i = 0; i < text.length; i++) {
    const c = text[i];
    if (quote) {
      if (c === quote) quote = "";
      else if (c === "\\") i++;
    } else if (c === '"' || c === "'") quote = c;
    else if (c === "(") depth++;
    else if (c === ")") depth--;
    else if (c === ";" && depth <= 0) {
      add(text.slice(start, i));
      start = i + 1;
    }
  }
  add(text.slice(start));
  return out;
}

class CSSStyleDeclaration {
  get _map() {
    return this._el._css || (this._el._css = declarations(this._el._a.get("style") || ""));
  }
  _save() {
    const el = this._el,
      map = this._map;
    let text = "";
    for (const [k, v] of map) text += (text ? " " : "") + `${k}: ${v};`;
    el._writing = true;
    if (text || el._a.has("style")) el.setAttribute("style", text);
    el._writing = false;
    el._css = map;
  }
  getPropertyValue(name) {
    return (this._map.get(dashed(String(name))) || "").replace(/\s*!important$/, "");
  }
  getPropertyPriority(name) {
    return /!important$/.test(this._map.get(dashed(String(name))) || "") ? "important" : "";
  }
  setProperty(name, value, priority) {
    name = dashed(String(name));
    if (value === null || value === undefined || value === "") {
      if (this._map.delete(name)) this._save();
      return;
    }
    value = String(value) + (priority ? " !important" : "");
    if (this._map.get(name) === value) return;
    this._map.set(name, value);
    this._save();
  }
  removeProperty(name) {
    const old = this.getPropertyValue(name);
    this.setProperty(name, "");
    return old;
  }
  item(i) {
    return [...this._map.keys()][i] || "";
  }
  get length() {
    return this._map.size;
  }
  get cssText() {
    return this._el._a.get("style") || "";
  }
  set cssText(v) {
    this._el.setAttribute("style", v);
  }
  get parentRule() {
    return null;
  }
  [Symbol.iterator]() {
    return this._map.keys();
  }
}
const styleRules = {
  get(style, key, self) {
    if (typeof key === "symbol" || key in style) return Reflect.get(style, key, style);
    if (/^\d+$/.test(key)) return style.item(+key);
    return style.getPropertyValue(key);
  },
  set(style, key, value) {
    if (key === "cssText") style.cssText = value;
    else if (typeof key === "string") {
      // A bare number is no length, and an invalid value changes nothing.
      const plain =
        /^(opacity|z-?index|flex|order|line-?height|font-?weight|zoom|--|grid|column-?count|fill|stroke)/i;
      if (typeof value !== "number" || value === 0 || plain.test(key))
        style.setProperty(key, value);
    }
    return true;
  },
  has(style, key) {
    return typeof key === "string" && (key in style || /^[a-zA-Z-]+$/.test(key));
  },
};
function styleOf(el) {
  if (!el._style) {
    const style = new CSSStyleDeclaration();
    Object.defineProperty(style, "_el", { value: el });
    el._style = new Proxy(style, styleRules);
  }
  return el._style;
}

function dataOf(el) {
  const name = (key) => "data-" + String(key).replace(/[A-Z]/g, (c) => "-" + c.toLowerCase());
  const keyOf = (n) => n.slice(5).replace(/-([a-z])/g, (_, c) => c.toUpperCase());
  return new Proxy(
    {},
    {
      get: (_, key) => (typeof key === "string" ? el._a.get(name(key)) : undefined),
      set: (_, key, value) => {
        el.setAttribute(name(key), value);
        return true;
      },
      has: (_, key) => typeof key === "string" && el._a.has(name(key)),
      deleteProperty: (_, key) => {
        el.removeAttribute(name(key));
        return true;
      },
      ownKeys: () => [...el._a.keys()].filter((n) => n.startsWith("data-")).map(keyOf),
      getOwnPropertyDescriptor: (_, key) =>
        el._a.has(name(key))
          ? { value: el._a.get(name(key)), enumerable: true, configurable: true, writable: true }
          : undefined,
    },
  );
}

// Values that code reads back before any style is known here.
const usual = {
  display: "block",
  visibility: "visible",
  position: "static",
  opacity: "1",
  overflow: "visible",
  float: "none",
  "font-size": "16px",
  "line-height": "24px",
  "font-family": "sans-serif",
  "font-weight": "400",
  color: "rgb(0, 0, 0)",
  "background-color": "rgba(0, 0, 0, 0)",
  "background-image": "none",
  transform: "none",
  direction: "ltr",
  "z-index": "auto",
  "transition-duration": "0s",
  "transition-delay": "0s",
  "animation-duration": "0s",
  "animation-delay": "0s",
  "animation-name": "none",
  "box-sizing": "border-box",
  "pointer-events": "auto",
  "text-align": "start",
  zoom: "1",
  cursor: "auto",
  content: "none",
};
const inline = new Set([
  "span",
  "a",
  "b",
  "i",
  "em",
  "strong",
  "img",
  "label",
  "small",
  "sub",
  "sup",
  "code",
  "input",
  "button",
  "select",
]);
function getComputedStyle(el) {
  const read = (name) => {
    name = dashed(String(name));
    const own = name !== "display" && el && el.style && el.style.getPropertyValue(name);
    if (own) return own;
    if (name.startsWith("--")) return rootVariable(name);
    if (name === "display" && el && el._a) return displayOf(el);
    if (name === "width") return view.width + "px";
    if (name === "height") return "20px";
    if (usual[name] !== undefined) return usual[name];
    return /^(margin|padding|border.*width|top|left|right|bottom|min|gap|outline)/.test(name)
      ? "0px"
      : "";
  };
  return new Proxy(
    {
      getPropertyValue: read,
      getPropertyPriority: () => "",
      length: 0,
      cssText: "",
      item: () => "",
    },
    {
      get: (target, key) => (typeof key === "symbol" || key in target ? target[key] : read(key)),
    },
  );
}
let rootVariables = null;
function rootVariable(name) {
  if (!rootVariables) {
    rootVariables = new Map();
    for (const el of document.getElementsByTagName("style")) {
      for (const m of el.textContent.matchAll(/(?::root|html)[^{}]*\{([^}]*)\}/g))
        for (const [k, v] of declarations(m[1])) if (k.startsWith("--")) rootVariables.set(k, v);
    }
  }
  return rootVariables.get(name) || "";
}
