// Storage, text encodings and copies of values.
const window = globalThis;
class Storage {
  getItem(k) {
    return this._m.get(String(k)) ?? null;
  }
  setItem(k, v) {
    this._m.set(String(k), String(v));
  }
  removeItem(k) {
    this._m.delete(String(k));
  }
  clear() {
    this._m.clear();
  }
  key(i) {
    return [...this._m.keys()][i] ?? null;
  }
  get length() {
    return this._m.size;
  }
}
// Nothing is written to disk. A new page starts with nothing.
function storage() {
  const box = new Storage();
  Object.defineProperty(box, "_m", { value: new Map() });
  return new Proxy(box, {
    get: (t, k) => (k in t ? (typeof t[k] === "function" ? t[k].bind(t) : t[k]) : t._m.get(k)),
    set: (t, k, v) => {
      t.setItem(k, v);
      return true;
    },
    deleteProperty: (t, k) => {
      t.removeItem(k);
      return true;
    },
    ownKeys: (t) => [...t._m.keys()],
    getOwnPropertyDescriptor: (t, k) =>
      t._m.has(k)
        ? { value: t._m.get(k), enumerable: true, configurable: true, writable: true }
        : undefined,
  });
}
class TextEncoder {
  get encoding() {
    return "utf-8";
  }
  encode(text = "") {
    const out = [];
    for (const ch of String(text)) {
      const c = ch.codePointAt(0);
      if (c < 128) out.push(c);
      else if (c < 2048) out.push(192 | (c >> 6), 128 | (c & 63));
      else if (c < 65536) out.push(224 | (c >> 12), 128 | ((c >> 6) & 63), 128 | (c & 63));
      else out.push(240 | (c >> 18), 128 | ((c >> 12) & 63), 128 | ((c >> 6) & 63), 128 | (c & 63));
    }
    return new Uint8Array(out);
  }
  encodeInto(text, into) {
    const b = this.encode(text);
    into.set(b.subarray(0, into.length));
    return { read: text.length, written: Math.min(b.length, into.length) };
  }
}
class TextDecoder {
  constructor(label = "utf-8") {
    this.encoding = String(label).toLowerCase();
  }
  decode(from) {
    if (!from) return "";
    const b =
      from instanceof Uint8Array
        ? from
        : new Uint8Array(from.buffer || from, from.byteOffset || 0, from.byteLength);
    let out = "";
    for (let i = 0; i < b.length;) {
      const c = b[i++];
      if (c < 128) out += String.fromCharCode(c);
      else {
        const n = c >= 240 ? 3 : c >= 224 ? 2 : 1;
        let v = c & (63 >> n);
        for (let k = 0; k < n; k++) v = (v << 6) | (b[i++] & 63);
        out += v <= 0x10ffff ? String.fromCodePoint(v) : "\ufffd";
      }
    }
    return out.replace(/^\ufeff/, "");
  }
}
const code64 = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
function btoa(text) {
  text = String(text);
  let out = "";
  for (let i = 0; i < text.length; i += 3) {
    const n = [0, 1, 2].map((k) => text.charCodeAt(i + k));
    if (n.some((c) => c > 255))
      wrong("The string contains characters outside of the Latin1 range.", "InvalidCharacterError");
    const v = (n[0] << 16) | ((n[1] || 0) << 8) | (n[2] || 0);
    out +=
      code64[v >> 18] +
      code64[(v >> 12) & 63] +
      (i + 1 < text.length ? code64[(v >> 6) & 63] : "=") +
      (i + 2 < text.length ? code64[v & 63] : "=");
  }
  return out;
}
function atob(text) {
  text = String(text).replace(/[\s=]/g, "");
  let out = "",
    bits = 0,
    held = 0;
  for (const c of text) {
    const v = code64.indexOf(c);
    if (v < 0) wrong("The string to be decoded is not correctly encoded.", "InvalidCharacterError");
    held = (held << 6) | v;
    bits += 6;
    if (bits >= 8) {
      bits -= 8;
      out += String.fromCharCode((held >> bits) & 255);
    }
  }
  return out;
}
function structuredClone(v, _, seen = new Map()) {
  if (v === null || typeof v !== "object") {
    if (typeof v === "function" || typeof v === "symbol")
      wrong("could not be cloned", "DataCloneError");
    return v;
  }
  if (seen.has(v)) return seen.get(v);
  if (v instanceof Date) return new Date(+v);
  if (v instanceof RegExp) return new RegExp(v.source, v.flags);
  if (ArrayBuffer.isView(v)) return v.slice();
  if (v instanceof ArrayBuffer) return v.slice(0);
  const out =
    v instanceof Map ? new Map() : v instanceof Set ? new Set() : Array.isArray(v) ? [] : {};
  seen.set(v, out);
  if (v instanceof Map)
    v.forEach((x, k) => out.set(structuredClone(k, 0, seen), structuredClone(x, 0, seen)));
  else if (v instanceof Set) v.forEach((x) => out.add(structuredClone(x, 0, seen)));
  else for (const k of Object.keys(v)) out[k] = structuredClone(v[k], 0, seen);
  return out;
}
const crypto = {
  // Enough for identifiers. A page here has no secret to protect.
  getRandomValues(a) {
    for (let i = 0; i < a.length; i++) a[i] = Math.floor(Math.random() * 4294967296);
    return a;
  },
  randomUUID() {
    return "10000000-1000-4000-8000-100000000000".replace(/[018]/g, (c) =>
      (+c ^ (Math.floor(Math.random() * 16) & (15 >> (+c / 4)))).toString(16),
    );
  },
  subtle: undefined,
};
