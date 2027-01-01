// The older way to ask, cancellation, forms and message ports.
class XMLHttpRequest extends EventTarget {
  constructor() {
    super();
    this.readyState = 0;
    this.status = 0;
    this.statusText = "";
    this.responseText = "";
    this.response = null;
    this.responseType = "";
    this.responseURL = "";
    this.timeout = 0;
    this.withCredentials = false;
    this.upload = new EventTarget();
  }
  open(method, address) {
    this._method = String(method).toUpperCase();
    this._address = address;
    this._move(1);
  }
  setRequestHeader() {}
  overrideMimeType() {}
  getAllResponseHeaders() {
    return this._type ? `content-type: ${this._type}\r\n` : "";
  }
  getResponseHeader(name) {
    return String(name).toLowerCase() === "content-type" ? this._type || null : null;
  }
  _move(state) {
    this.readyState = state;
    fire(this, new Event("readystatechange"));
  }
  _end(type) {
    fire(this, new ProgressEvent(type));
    fire(this, new ProgressEvent("loadend"));
  }
  send() {
    this._sent = obtain(
      this._address,
      this._method,
      (found, url) => {
        this.status = found.status;
        this.responseURL = url;
        this._type = found.type;
        this._move(2);
        const text = found.body;
        if (this.responseType === "json") {
          try {
            this.response = JSON.parse(text);
          } catch {
            this.response = null;
          }
        } else if (this.responseType === "document")
          this.response = this.responseXML = parseDocument(text);
        else {
          this.response =
            this.responseType === "arraybuffer"
              ? new TextEncoder().encode(text).buffer
              : this.responseType === "blob"
                ? new Blob([text])
                : text;
          if (!this.responseType || this.responseType === "text") this.responseText = text;
        }
        this._move(4);
        this._end("load");
      },
      () => {
        this._move(4);
        this._end("error");
      },
    );
  }
  abort() {
    unschedule(this._sent);
    this._end("abort");
  }
}
["UNSENT", "OPENED", "HEADERS_RECEIVED", "LOADING", "DONE"].forEach((name, i) => {
  XMLHttpRequest[name] = XMLHttpRequest.prototype[name] = i;
});
class AbortSignal extends EventTarget {
  constructor() {
    super();
    this.aborted = false;
    this.reason = undefined;
  }
  throwIfAborted() {
    if (this.aborted) throw this.reason;
  }
  static abort(reason) {
    const c = new AbortController();
    c.abort(reason);
    return c.signal;
  }
  static timeout() {
    return new AbortSignal();
  }
  static any() {
    return new AbortSignal();
  }
}
class AbortController {
  constructor() {
    this.signal = new AbortSignal();
  }
  abort(reason) {
    const s = this.signal;
    if (s.aborted) return;
    s.aborted = true;
    s.reason = reason ?? new DOMException("signal is aborted without reason", "AbortError");
    fire(s, new Event("abort"));
  }
}
class FormData {
  constructor(form) {
    this._list = [];
    if (form)
      for (const el of form.elements)
        if (el._a.get("name") && (!/^(checkbox|radio)$/.test(el.type) || el.checked))
          this.append(el._a.get("name"), el.value);
  }
  append(k, v) {
    this._list.push([String(k), v]);
  }
  set(k, v) {
    this.delete(k);
    this.append(k, v);
  }
  delete(k) {
    this._list = this._list.filter((e) => e[0] !== k);
  }
  get(k) {
    const e = this._list.find((e) => e[0] === k);
    return e ? e[1] : null;
  }
  getAll(k) {
    return this._list.filter((e) => e[0] === k).map((e) => e[1]);
  }
  has(k) {
    return this._list.some((e) => e[0] === k);
  }
  entries() {
    return this._list[Symbol.iterator]();
  }
  keys() {
    return this._list.map((e) => e[0])[Symbol.iterator]();
  }
  values() {
    return this._list.map((e) => e[1])[Symbol.iterator]();
  }
  [Symbol.iterator]() {
    return this.entries();
  }
  forEach(call) {
    for (const [k, v] of this._list) call(v, k, this);
  }
}
class MessagePort extends EventTarget {
  postMessage(data) {
    const to = this._other;
    later(() => to && fire(to, new MessageEvent("message", { data })));
  }
  start() {}
  close() {
    this._other = null;
  }
}
class MessageChannel {
  constructor() {
    this.port1 = new MessagePort();
    this.port2 = new MessagePort();
    this.port1._other = this.port2;
    this.port2._other = this.port1;
  }
}
class BroadcastChannel extends EventTarget {
  constructor(name) {
    super();
    this.name = name;
  }
  postMessage() {}
  close() {}
}
