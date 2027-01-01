// Data from the page's own site. The host decides what may be asked for.
class Headers {
  constructor(from) {
    this._map = new Map();
    if (from)
      for (const [k, v] of from instanceof Headers
        ? from
        : Array.isArray(from)
          ? from
          : Object.entries(from))
        this.append(k, v);
  }
  append(k, v) {
    k = String(k).toLowerCase();
    this._map.set(k, this._map.has(k) ? `${this._map.get(k)}, ${v}` : String(v));
  }
  set(k, v) {
    this._map.set(String(k).toLowerCase(), String(v));
  }
  get(k) {
    return this._map.get(String(k).toLowerCase()) ?? null;
  }
  has(k) {
    return this._map.has(String(k).toLowerCase());
  }
  delete(k) {
    this._map.delete(String(k).toLowerCase());
  }
  forEach(call, self) {
    this._map.forEach((v, k) => call.call(self, v, k, this));
  }
  keys() {
    return this._map.keys();
  }
  values() {
    return this._map.values();
  }
  entries() {
    return this._map.entries();
  }
  [Symbol.iterator]() {
    return this.entries();
  }
}
class Blob {
  constructor(parts = [], options = {}) {
    this._text = parts
      .map((p) =>
        p instanceof Blob
          ? p._text
          : typeof p === "string"
            ? p
            : p && p.byteLength !== undefined
              ? new TextDecoder().decode(p)
              : String(p),
      )
      .join("");
    this.type = options.type || "";
  }
  get size() {
    return new TextEncoder().encode(this._text).length;
  }
  text() {
    return Promise.resolve(this._text);
  }
  arrayBuffer() {
    return Promise.resolve(new TextEncoder().encode(this._text).buffer);
  }
  slice(a, b) {
    return new Blob([this._text.slice(a, b)], { type: this.type });
  }
}
class File extends Blob {
  constructor(parts, name, options) {
    super(parts, options);
    this.name = name;
    this.lastModified = 0;
  }
}
class Body_ {
  get bodyUsed() {
    return false;
  }
  get body() {
    return null;
  }
  text() {
    return Promise.resolve(this._text);
  }
  json() {
    return new Promise((done) => done(JSON.parse(this._text)));
  }
  arrayBuffer() {
    return Promise.resolve(new TextEncoder().encode(this._text).buffer);
  }
  blob() {
    return Promise.resolve(new Blob([this._text]));
  }
  formData() {
    return Promise.reject(new TypeError("No form data"));
  }
}
class Response extends Body_ {
  constructor(body = "", init = {}) {
    super();
    this._text =
      body === null || body === undefined ? "" : body instanceof Blob ? body._text : String(body);
    this.status = init.status ?? 200;
    this.statusText = init.statusText || "";
    this.headers = new Headers(init.headers);
    this.url = init.url || "";
    this.redirected = false;
    this.type = "basic";
  }
  get ok() {
    return this.status >= 200 && this.status < 300;
  }
  clone() {
    return new Response(this._text, this);
  }
  static json(v, init) {
    return new Response(JSON.stringify(v), init);
  }
  static error() {
    return new Response("", { status: 0 });
  }
}
class Request extends Body_ {
  constructor(from, init = {}) {
    super();
    const old = from instanceof Request ? from : null;
    this.url = old ? old.url : host.resolve(document.baseURI, String(from)) || "";
    this.method = (init.method || (old && old.method) || "GET").toUpperCase();
    this.headers = new Headers(init.headers || (old && old.headers));
    this._text = init.body ?? "";
    this.signal = init.signal || null;
    this.credentials = "omit";
    this.mode = "same-origin";
  }
  clone() {
    return new Request(this);
  }
}
const waiting = { count: 0 };
function obtain(address, method, done, failed) {
  const url = host.file(address);
  if (url === null || method !== "GET") return later(failed);
  const found = host.load("data", url);
  // Not here yet. This run goes on without it, and the next one has it.
  if (found === null) {
    waiting.count++;
    return 0;
  }
  return schedule(() => (found === false ? failed() : done(found, url)), 5, []);
}
function fetch(from, init = {}) {
  const request = new Request(from, init || {});
  return new Promise((done, fail) => {
    if (request.signal && request.signal.aborted)
      return fail(new DOMException("The operation was aborted.", "AbortError"));
    obtain(
      request.url,
      request.method,
      (found, url) =>
        done(
          new Response(found.body, {
            status: found.status,
            headers: { "content-type": found.type },
            url,
          }),
        ),
      () => fail(new TypeError("Failed to fetch")),
    );
  });
}
