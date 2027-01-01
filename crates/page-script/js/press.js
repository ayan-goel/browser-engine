// What a person can press, and what a press does. The renderer knows an
// element only by its number, which every run of the same page counts alike.
const PRESS = "data-be-press";
function eachElement(visit) {
  let count = 0;
  (function inside(root) {
    for (let n = root.firstChild; n; n = n.nextSibling) {
      if (n.nodeType !== ELEMENT) continue;
      visit(n, count++);
      inside(n);
      if (n._shadow) inside(n._shadow);
    }
  })(document);
}
const toggles = (el) => el.localName === "input" && /^(checkbox|radio)$/.test(el.type);
const labelled = (el) => {
  const id = el._a.get("for");
  return id ? document.getElementById(id) : under(el, toggles)[0] || null;
};
const listens = (el) =>
  typeof el.onclick === "function" ||
  ["click", "mousedown", "pointerdown", "mouseup", "pointerup"].some(
    (type) => el._on && el._on.get(type) && el._on.get(type).length,
  );
// A listener on a large part of the page hears presses on what it holds.
const small = (el) => el.getElementsByTagName("*").length <= 40;
function pressable(el) {
  const name = el.localName;
  if (/^(html|body|main|form|summary)$/.test(name) || el._a.has("disabled")) return false;
  if (name === "a") {
    const href = el._a.get("href");
    // Any other link leads somewhere, and the browser follows it itself.
    if (href !== undefined && !/^(#.*|javascript:.*|)$/.test(href.trim())) return false;
    return listens(el) || (href !== undefined && !/^#./.test(href.trim()));
  }
  if (name === "label") {
    const control = labelled(el);
    return !!control && toggles(control);
  }
  if (name === "button")
    return listens(el) || !/^submit$/i.test(el._a.get("type") || "") || !el.closest("form");
  if (name === "input") return toggles(el) || (/^button$/.test(el.type) && listens(el));
  if (/^(button|tab|switch|checkbox|radio|option|menuitem.*)$/.test(el._a.get("role") || ""))
    return true;
  return (listens(el) || el._a.has("aria-expanded")) && small(el);
}
// Number what can be pressed, just before the document leaves.
function mark() {
  // A list often listens for all of its entries and asks which one was hit,
  // so each of them answers under a number of its own.
  const inside = new Set();
  eachElement((el, number) => {
    el._a.delete(PRESS);
    const whole = /^(a|button|label|select|summary)$/.test(el.localName);
    const own = pressable(el);
    const part = inside.has(el.parentNode) && !whole && !el._a.has("disabled");
    if (!whole && (part || (own && listens(el)))) inside.add(el);
    if ((own || part || (inside.has(el.parentNode) && bare(el))) && isShown(el))
      el._a.set(PRESS, String(number));
  });
}
// An anchor that leads nowhere by itself.
const bare = (el) => el.localName === "a" && !el._a.has("href");
function clickOn(el) {
  const input = toggles(el) && !el._a.has("disabled");
  const before = el.checked;
  const group = [];
  if (input) {
    if (el.type === "radio" && el._a.get("name"))
      for (const other of document.querySelectorAll("input[type=radio]"))
        if (other !== el && other.checked && other._a.get("name") === el._a.get("name")) {
          group.push(other);
          other.checked = false;
        }
    el.checked = el.type === "radio" || !before;
  }
  const click = new MouseEvent("click", { bubbles: true, cancelable: true, composed: true });
  if (!fire(el, click)) {
    if (input) {
      el.checked = before;
      for (const other of group) other.checked = true;
    }
    return;
  }
  if (input && el.checked !== before) {
    fire(el, new Event("input", { bubbles: true }));
    fire(el, new Event("change", { bubbles: true }));
  }
  const control = el.localName === "label" && labelled(el);
  if (control && toggles(control)) clickOn(control);
}
function press(number) {
  let found = null;
  eachElement((el, count) => {
    if (count === number) found = el;
  });
  if (!found) return false;
  const kind = { bubbles: true, cancelable: true, composed: true };
  fire(found, new eventKinds.PointerEvent("pointerover", kind));
  fire(found, new MouseEvent("mouseover", kind));
  fire(found, new eventKinds.PointerEvent("pointerdown", kind));
  if (fire(found, new MouseEvent("mousedown", kind))) found.focus();
  fire(found, new eventKinds.PointerEvent("pointerup", kind));
  fire(found, new MouseEvent("mouseup", kind));
  clickOn(found);
  return true;
}
