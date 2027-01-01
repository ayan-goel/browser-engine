// Addresses. The host joins and checks them, and this only takes them apart.
class URLSearchParams {
  constructor(from = "") {
    this._list = [];
    if (typeof from === "string") {
      for (const part of from.replace(/^\?/, "").split("&"))
        if (part) {
          const at = part.indexOf("=");
          this._list.push([
            plain(at < 0 ? part : part.slice(0, at)),
            at < 0 ? "" : plain(part.slice(at + 1)),
          ]);
        }
    } else if (from && typeof from[Symbol.iterator] === "function")
      for (const [k, v] of from) this._list.push([String(k), String(v)]);
    else for (const k in from) this._list.push([k, String(from[k])]);
  }
  _save() {
    if (this._url) this._url._query(this.toString());
  }
  append(k, v) {
    this._list.push([String(k), String(v)]);
    this._save();
  }
  delete(k) {
    this._list = this._list.filter((e) => e[0] !== k);
    this._save();
  }
  get(k) {
    const e = this._list.find((e) => e[0] === String(k));
    return e ? e[1] : null;
  }
  getAll(k) {
    return this._list.filter((e) => e[0] === k).map((e) => e[1]);
  }
  has(k) {
    return this._list.some((e) => e[0] === String(k));
  }
  set(k, v) {
    const e = this._list.find((e) => e[0] === String(k));
    if (e) {
      e[1] = String(v);
      this._list = this._list.filter((o) => o === e || o[0] !== e[0]);
    } else this._list.push([String(k), String(v)]);
    this._save();
  }
  sort() {
    this._list.sort((a, b) => (a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : 0));
    this._save();
  }
  forEach(call, self) {
    for (const [k, v] of this._list) call.call(self, v, k, this);
  }
  keys() {
    return this._list.map((e) => e[0])[Symbol.iterator]();
  }
  values() {
    return this._list.map((e) => e[1])[Symbol.iterator]();
  }
  entries() {
    return this._list.map((e) => [...e])[Symbol.iterator]();
  }
  [Symbol.iterator]() {
    return this.entries();
  }
  get size() {
    return this._list.length;
  }
  toString() {
    const form = (s) =>
      encodeURIComponent(s)
        .replace(/%20/g, "+")
        .replace(/[!'()~]/g, (c) => "%" + c.charCodeAt(0).toString(16).toUpperCase());
    return this._list.map(([k, v]) => `${form(k)}=${form(v)}`).join("&");
  }
}
function plain(s) {
  s = s.replace(/\+/g, " ");
  try {
    return decodeURIComponent(s);
  } catch {
    return s;
  }
}

const shape =
  /^([a-z][a-z0-9+.-]*:)(?:\/\/(?:([^/?#@:]*)(?::([^/?#@]*))?@)?((?:\[[^\]]*\]|[^/?#:]*))(?::(\d*))?)?([^?#]*)(\?[^#]*)?(#.*)?$/i;
class URL {
  constructor(address, base) {
    const href = host.resolve(base === undefined ? "" : String(base), String(address));
    if (href === null) throw new TypeError(`Invalid URL: ${address}`);
    this._set(href);
  }
  _set(href) {
    const m = shape.exec(href) || [];
    Object.defineProperty(this, "_p", {
      value: {
        protocol: (m[1] || "").toLowerCase(),
        username: m[2] || "",
        password: m[3] || "",
        hostname: (m[4] || "").toLowerCase(),
        port: m[5] || "",
        pathname: m[6] || (m[4] ? "/" : ""),
        search: m[7] === "?" ? "" : m[7] || "",
        hash: m[8] === "#" ? "" : m[8] || "",
        slashes: m[4] !== undefined,
      },
      writable: true,
      configurable: true,
    });
  }
  get href() {
    const p = this._p;
    return (
      p.protocol +
      (p.slashes
        ? "//" +
          (p.username ? p.username + (p.password ? ":" + p.password : "") + "@" : "") +
          this.host
        : "") +
      p.pathname +
      p.search +
      p.hash
    );
  }
  set href(v) {
    const href = host.resolve("", String(v));
    if (href === null) throw new TypeError("Invalid URL");
    this._set(href);
  }
  get host() {
    return this._p.hostname + (this._p.port ? ":" + this._p.port : "");
  }
  set host(v) {
    [this._p.hostname, this._p.port = ""] = String(v).split(":");
  }
  get origin() {
    return /^https?:$/.test(this._p.protocol) ? `${this._p.protocol}//${this.host}` : "null";
  }
  get searchParams() {
    if (!this._q) {
      const q = new URLSearchParams(this._p.search);
      q._url = this;
      Object.defineProperty(this, "_q", { value: q, writable: true, configurable: true });
    }
    return this._q;
  }
  _query(text) {
    this._p.search = text ? "?" + text : "";
  }
  toString() {
    return this.href;
  }
  toJSON() {
    return this.href;
  }
  static canParse(a, b) {
    return host.resolve(b === undefined ? "" : String(b), String(a)) !== null;
  }
  static parse(a, b) {
    try {
      return new URL(a, b);
    } catch {
      return null;
    }
  }
  static createObjectURL() {
    return "blob:null/0";
  }
  static revokeObjectURL() {}
}
for (const key of [
  "protocol",
  "username",
  "password",
  "hostname",
  "port",
  "pathname",
  "search",
  "hash",
])
  Object.defineProperty(URL.prototype, key, {
    get() {
      return this._p[key];
    },
    set(v) {
      v = String(v);
      if (key === "search") {
        v = v && v !== "?" ? (v[0] === "?" ? v : "?" + v) : "";
        if (this._q) this._q._list = new URLSearchParams(v)._list;
      }
      if (key === "hash") v = v && v !== "#" ? (v[0] === "#" ? v : "#" + v) : "";
      if (key === "pathname" && v[0] !== "/") v = "/" + v;
      if (key === "protocol") v = v.replace(/:?$/, ":");
      this._p[key] = v;
    },
    enumerable: true,
    configurable: true,
  });

// Where the page believes it is. A script can ask to leave, and that stays a wish.
const page = new URL(host.address);
const moves = [];
Object.assign(page, {
  assign(v) {
    const to = host.resolve(document.baseURI, String(v));
    if (to) {
      if (to.split("#")[0] === page.href.split("#")[0]) page._set(to);
      else moves.push(to);
    }
  },
  replace(v) {
    this.assign(v);
  },
  reload() {
    moves.push(page.href);
  },
  ancestorOrigins: { length: 0 },
});
Object.defineProperty(page, "href", {
  get: () => Object.getOwnPropertyDescriptor(URL.prototype, "href").get.call(page),
  set: (v) => page.assign(v),
  enumerable: true,
});
const history = {
  length: 1,
  state: null,
  scrollRestoration: "auto",
  pushState(state, _, to) {
    this.state = state;
    if (to !== undefined && to !== null) {
      const next = host.resolve(document.baseURI, String(to));
      if (next === null || new URL(next).origin !== page.origin)
        wrong("A history state object with that URL cannot be created.", "SecurityError");
      page._set(next);
    }
  },
  replaceState(state, _, to) {
    this.pushState(state, _, to);
  },
  back() {},
  forward() {},
  go() {},
};
