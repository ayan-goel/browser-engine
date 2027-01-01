// Runs a page's scripts in order, then hands the document back as markup.
let running = null;
const view = { width: host.width, height: host.height };
const document = new Document();
let stage = "parsing";

const classic = (el) => {
  const t = (el._a.get("type") || "").trim().toLowerCase();
  return !t || /^(text|application)\/(x-)?(java|ecma)script$/.test(t);
};
const modular = (el) => (el._a.get("type") || "").trim().toLowerCase() === "module";
function execute(el, source, name) {
  const before = running;
  running = modular(el) ? null : el;
  try {
    if (modular(el)) host.module(source, name);
    else host.run(source, name);
  } catch (error) {
    report(error);
    fire(
      window,
      new eventKinds.ErrorEvent("error", {
        message: String((error && error.message) || error),
        error,
        filename: name,
      }),
    );
  } finally {
    running = before;
  }
}
const ended = (el, type) => fire(el, new Event(type));
// A script that another one added. Its address has to belong to this site.
function started(el) {
  if (el._done || (stage === "parsing" && !running)) return;
  if (!classic(el) && !modular(el)) return;
  const src = el._a.get("src");
  if (src === undefined) {
    if (!el.firstChild) return;
    el._done = true;
    execute(el, el.textContent, page.href);
    return;
  }
  el._done = true;
  const url = host.file(src),
    found = url && host.load("code", url);
  if (found === null) {
    waiting.count++;
    return;
  }
  later(() => {
    if (!found || !expected(el, found)) return ended(el, "error");
    execute(el, found.body, url);
    ended(el, "load");
  });
}
// Pictures and sheets are fetched later, with the finished document.
function arrived(el) {
  if (
    el.localName === "img"
      ? !(el._a.has("src") || el._a.has("srcset"))
      : !/stylesheet|preload/.test(el._a.get("rel") || "")
  )
    return;
  if (!el._told) {
    el._told = true;
    later(() => {
      el._told = false;
      ended(el, "load");
    });
  }
}

const scripts = [];
let whole = true;
function open() {
  grow(host.parse(host.html, true), document);
  document._ready = "loading";
  for (const el of document.querySelectorAll("meta[http-equiv]"))
    if (el.httpEquiv.toLowerCase() === "content-security-policy") host.restrict(el.content);
  const inline_ = host.inline();
  walk(document, (el) => {
    if (el.nodeType !== ELEMENT || el.localName !== "script") return;
    el._done = true;
    const type = (el._a.get("type") || "").trim().toLowerCase();
    if (type === "importmap") {
      try {
        host.imports(el.textContent);
      } catch (error) {
        report(error);
      }
      return;
    }
    const isModule = modular(el);
    if (!isModule && (!classic(el) || el._a.has("nomodule"))) return;
    const src = el._a.get("src"),
      url = src === undefined ? page.href : host.file(src);
    if (!url) return;
    if (src === undefined && !inline_) return;
    const found = src === undefined ? { body: el.textContent } : host.load("script", url);
    if (src === undefined && !found.body.trim()) return;
    if (isModule && found !== false && !host.graph(url, src === undefined ? found.body : undefined))
      whole = false;
    scripts.push({
      el,
      url,
      found,
      src,
      late: isModule || (src !== undefined && (el._a.has("defer") || el._a.has("async"))),
    });
  });
  // The renderer needs these sheets in any case, so they cost nothing extra.
  if (scripts.length)
    for (const el of under(document, (n) => n.localName === "link")) {
      const url =
        /(^|\s)stylesheet(\s|$)/i.test(el._a.get("rel") || "") &&
        host.file(el._a.get("href") || "");
      const media = el._a.get("media");
      if (url && !/alternate/i.test(el._a.get("rel")) && !(media && !host.media(media)))
        if (host.load("style", url) === null) whole = false;
    }
  return whole && scripts.every((s) => s.found !== null);
}
// A page may say which file it means. Another one under that name never runs.
const expected = (el, found) => {
  const described = el._a.get("integrity");
  return !described || host.holds(described, found.body);
};
function play(item) {
  if (item.found && expected(item.el, item.found)) {
    execute(item.el, item.found.body, item.src === undefined ? page.href : item.url);
    if (item.src !== undefined) ended(item.el, "load");
  } else if (item.src !== undefined) ended(item.el, "error");
}
// Each call does one piece of work, so the host can drain jobs in between.
const steps = [];
function plan() {
  for (const s of scripts) if (!s.late) steps.push(() => play(s));
  steps.push(() => {
    stage = "interactive";
    document._ready = "interactive";
    fire(document, new Event("readystatechange"));
  });
  for (const s of scripts) if (s.late) steps.push(() => play(s));
  steps.push(() => fire(document, new Event("DOMContentLoaded", { bubbles: true })));
  steps.push(() => {
    document._ready = "complete";
    fire(document, new Event("readystatechange"));
    fire(window, new Event("load"));
  });
  steps.push(() => fire(window, new eventKinds.PageTransitionEvent("pageshow")));
}
function advance(until) {
  if (steps.length) {
    steps.shift()();
    return true;
  }
  return tick(until);
}

const weigh = (root) => {
  let text = 0;
  (function visit(p) {
    for (let n = p.firstChild; n; n = n.nextSibling) {
      if (n.nodeType === TEXT) text += n._data.trim().length;
      else if (
        n.nodeType === ELEMENT &&
        !/^(script|style|template|noscript|head)$/.test(n.localName)
      ) {
        visit(n);
        if (n._shadow) visit(n._shadow);
      }
    }
  })(root);
  return text;
};
// A shadow tree has no counterpart in the page's markup, so its content takes the
// host's place with the host's own children in their slots.
function flatten(root) {
  for (let n = root.firstChild; n;) {
    const next = n.nextSibling;
    if (n.nodeType === ELEMENT) {
      if (n._shadow) {
        const own = [...n.childNodes],
          shadow = n._shadow;
        for (const c of own) unlink(c);
        const slots = under(shadow, (s) => s.localName === "slot");
        for (const c of own) {
          const name = (c._a && c._a.get("slot")) || "",
            slot = slots.find((s) => (s._a.get("name") || "") === name);
          if (slot) {
            if (!slot._filled) {
              slot._filled = true;
              while (slot.firstChild) unlink(slot.firstChild);
            }
            link(slot, c, null);
          }
        }
        for (const c of [...shadow.childNodes]) {
          unlink(c);
          if (c.localName !== "style" && c.localName !== "link") link(n, c, null);
        }
        n._shadow = null;
      }
      flatten(n);
    }
    n = next;
  }
}
function close(ran) {
  mark();
  flatten(document);
  for (const el of under(document, (n) => n.localName === "style"))
    if (el._sheet && el._sheet._edited) {
      const text =
        el._sheet._whole !== undefined ? el._sheet._text : el.textContent + "\n" + el._sheet._text;
      while (el.firstChild) unlink(el.firstChild);
      link(el, newText(text), null);
    }
  const adopted = document.adoptedStyleSheets.map((s) => s._text).join("\n");
  if (adopted && document.head) {
    const el = make("style");
    link(el, newText(adopted), null);
    link(document.head, el, null);
  }
  for (const el of under(
    document,
    (n) =>
      n.localName === "script" ||
      (ran && n.localName === "noscript") ||
      n.localName === "template" ||
      // A picture that only counts the visit would cost a fetch of its own.
      (n.localName === "img" && host.skipped(host.file(n._a.get("src") || "") || "")) ||
      (n.localName === "link" && !/stylesheet|icon|canonical/.test(n._a.get("rel") || "")),
  ))
    if (el.parentNode) unlink(el);
  return serialize(document);
}
