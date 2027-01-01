// Whether an element shows, from what the page's sheets say about `display`.
let shownRules = null;
// What was measured holds until the document changes.
let changes = 0;
function restyle(el) {
  changes++;
  if (/^(style|link|head)$/.test(el.localName || "")) shownRules = null;
}
// How many elements a rule could fit decides the cost, so file each one
// under the most exact name in its last part.
function displayRules() {
  if (shownRules) return shownRules;
  const rules = (shownRules = new Map());
  let order = 0;
  const texts = [];
  for (const el of under(
    document,
    (n) =>
      n.localName === "style" ||
      (n.localName === "link" && /stylesheet/.test(n._a.get("rel") || "") && !n._a.has("disabled")),
  )) {
    // What a page says to readers without scripts does not hold here.
    if (el.closest("noscript")) continue;
    const media = el._a.get("media");
    if (media && !host.media(media)) continue;
    texts.push(
      el.localName === "style" ? el.textContent : host.file(el._a.get("href") || "") || "",
    );
    texts.push(el.localName === "style" ? "" : "file");
  }
  for (const [selectors, value, important] of host.displays(texts)) {
    order++;
    for (const selector of selectors.match(/(?:[^,()]|\([^()]*(?:\([^()]*\)[^()]*)*\))+/g) || []) {
      const text = selector.trim();
      if (!text || /::|:(before|after|hover|focus|active)/.test(text)) continue;
      const last = /[^\s>+~]*$/.exec(text.replace(/\([^)]*\)/g, ""))[0];
      const key = (/#[\w-]+/.exec(last) ||
        /\.[\w-]+/.exec(last) ||
        /^[\w-]+/.exec(last) || [""])[0];
      const count = (pattern) => (text.match(pattern) || []).length;
      const weight =
        (important ? 1e12 : 0) +
        count(/#[\w-]+/g) * 1e10 +
        count(/\.[\w-]+|\[|:(?!not|is|where|has)[\w-]/g) * 1e8 +
        count(/(^|[\s>+~(])[a-z]/gi) * 1e6 +
        order;
      if (!rules.has(key)) rules.set(key, []);
      rules.get(key).push({ text, value, weight });
    }
  }
  return rules;
}
function displayOf(el) {
  const own = el.style && el.style.display;
  const rules = displayRules();
  const important = own && el.style.getPropertyPriority("display");
  if (important) return own;
  let best = null;
  const look = (key) => {
    for (const rule of rules.get(key) || []) {
      if (best && best.weight > rule.weight) continue;
      try {
        if (matches(el, rule.text)) best = rule;
      } catch {
        // A selector from a sheet that this browser does not know fits nothing.
      }
    }
  };
  if (rules.size) {
    const id = el._a.get("id");
    if (id) look("#" + id);
    for (const name of (el._a.get("class") || "").split(/\s+/)) if (name) look("." + name);
    look(el.localName);
    look("");
  }
  if (own && !(best && best.weight > 1e12)) return own;
  if (best && !/^(inherit|initial|unset|revert)/.test(best.value)) return best.value;
  if (el._a.has("hidden") || /^(script|style|head|template|noscript)$/.test(el.localName))
    return "none";
  return inline.has(el.localName) ? "inline" : "block";
}
function isShown(el) {
  if (el._seenAt === changes) return el._seen;
  const above = el.parentNode || el._host;
  const seen =
    el.isConnected &&
    displayOf(el) !== "none" &&
    (!above || above.nodeType !== ELEMENT || isShown(above));
  el._seenAt = changes;
  return (el._seen = seen);
}
