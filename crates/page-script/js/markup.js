// Markup in both directions, fragments and copies.
const empty = new Set("area base br col embed hr img input link meta source track wbr".split(" "));
const rawText = new Set(["script", "style", "xmp", "iframe", "noembed", "noframes", "plaintext"]);

function grow(flat, parent) {
  let at = 0;
  const open = [parent];
  while (at < flat.length) {
    const top = open[open.length - 1],
      code = flat[at++];
    if (code === 0) {
      open.pop();
      continue;
    }
    if (code === ELEMENT) {
      const name = flat[at++],
        foreign = flat[at++],
        count = flat[at++];
      const el = make(
        name,
        foreign || name === "svg"
          ? SVG
          : name === "math"
            ? "http://www.w3.org/1998/Math/MathML"
            : HTML,
        true,
      );
      for (let i = 0; i < count; i++) el._a.set(flat[at++], flat[at++]);
      link(top, el, null);
      open.push(el._content || el);
    } else if (code === TEXT) link(top, newText(flat[at++]), null);
    else if (code === COMMENT) link(top, new Comment(flat[at++]), null);
    else {
      const type = init(Object.create(DocumentType.prototype), DOCTYPE, "html");
      type.name = flat[at++];
      type.publicId = type.systemId = "";
      link(top, type, null);
    }
  }
}
function fragment(html, context) {
  const out = new DocumentFragment();
  html = String(html);
  if (!html.includes("<") && !html.includes("&")) {
    if (html) link(out, newText(html), null);
    return out;
  }
  if (context && context.namespaceURI === SVG && context.localName !== "foreignObject") {
    const temp = new DocumentFragment();
    grow(host.parse(`<svg>${html}</svg>`, false), temp);
    if (temp.firstChild)
      for (const n of [...temp.firstChild.childNodes]) {
        unlink(n);
        link(out, n, null);
      }
    return out;
  }
  grow(host.parse(html, false), out);
  return out;
}

const escapeText = (s) =>
  s.replace(
    /[&<>\u00a0]/g,
    (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", "\u00a0": "&nbsp;" })[c],
  );
const escapeValue = (s) =>
  s.replace(
    /[&"\u00a0<>]/g,
    (c) => ({ "&": "&amp;", '"': "&quot;", "\u00a0": "&nbsp;", "<": "&lt;", ">": "&gt;" })[c],
  );
function serialize(node, out = null) {
  const top = !out;
  out = out || [];
  switch (node.nodeType) {
    case ELEMENT: {
      let tag = "<" + node.localName;
      for (const [k, v] of node._a) tag += v === "" ? ` ${k}=""` : ` ${k}="${escapeValue(v)}"`;
      out.push(tag + ">");
      if (node.namespaceURI === HTML && empty.has(node.localName)) break;
      if (rawText.has(node.localName) && node.namespaceURI === HTML) out.push(node.textContent);
      else for (let n = (node._content || node).firstChild; n; n = n.nextSibling) serialize(n, out);
      out.push(`</${node.localName}>`);
      break;
    }
    case TEXT:
      out.push(escapeText(node._data));
      break;
    case COMMENT:
      out.push(`<!--${node._data}-->`);
      break;
    case DOCTYPE:
      out.push(`<!DOCTYPE ${node.name}>`);
      break;
    default:
      for (let n = node.firstChild; n; n = n.nextSibling) serialize(n, out);
  }
  return top ? out.join("") : "";
}
function inner(node) {
  const out = [];
  for (let n = (node._content || node).firstChild; n; n = n.nextSibling)
    if (rawText.has(node.localName) && n.nodeType === TEXT) out.push(n._data);
    else serialize(n, out);
  return out.join("");
}
function copy(node, deep) {
  let twin;
  if (node.nodeType === ELEMENT) {
    twin = make(node.localName, node.namespaceURI);
    for (const [k, v] of node._a) twin._a.set(k, v);
    if (node._content && deep)
      for (let n = node._content.firstChild; n; n = n.nextSibling)
        link(twin._content, copy(n, true), null);
    if (node._value !== undefined) twin._value = node._value;
  } else if (node.nodeType === TEXT) return newText(node._data);
  else if (node.nodeType === COMMENT) return new Comment(node._data);
  else twin = node.nodeType === DOCUMENT ? new Document() : new DocumentFragment();
  if (deep) for (let n = node.firstChild; n; n = n.nextSibling) link(twin, copy(n, true), null);
  return twin;
}
