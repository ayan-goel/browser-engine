// Selectors: parsed once into a chain that is checked from right to left.
const chains = new Map();

function parseSelector(text) {
  text = String(text);
  const known = chains.get(text);
  if (known) return known;
  let i = 0;
  const bad = () => wrong(`'${text}' is not a valid selector.`, "SyntaxError");
  const space = () => {
    const from = i;
    while (/\s/.test(text[i] || "")) i++;
    return i > from;
  };
  const word = () => {
    let out = "";
    for (; i < text.length; i++) {
      const c = text[i];
      if (c === "\\") {
        const hex = /^[0-9a-f]{1,6}\s?/i.exec(text.slice(i + 1, i + 8));
        if (hex) {
          out += String.fromCodePoint(parseInt(hex[0], 16) || 0xfffd);
          i += hex[0].length;
        } else out += text[++i] || "";
      } else if (/[\w-]/.test(c) || c > "\x7f") out += c;
      else break;
    }
    return out || bad();
  };
  const inside = () => {
    let depth = 1,
      from = ++i;
    for (; i < text.length; i++) {
      if (text[i] === '"' || text[i] === "'") {
        const q = text[i++];
        while (i < text.length && text[i] !== q) i++;
      } else if (text[i] === "(") depth++;
      else if (text[i] === ")" && !--depth) return text.slice(from, i++);
    }
    return bad();
  };
  const compound = () => {
    const tests = [];
    for (;;) {
      const c = text[i];
      if (c === "*") {
        i++;
        tests.push(() => true);
      } else if (c === "#") {
        i++;
        const id = word();
        tests.push((n) => n._a.get("id") === id);
      } else if (c === ".") {
        i++;
        const name = word();
        tests.push((n) => hasClass(n, name));
      } else if (c === "[") tests.push(attribute());
      else if (c === ":") {
        i++;
        if (text[i] === ":") {
          i++;
          word();
          tests.push(() => false);
          continue;
        }
        const name = word().toLowerCase();
        tests.push(pseudo(name, text[i] === "(" ? inside() : null) || bad());
      } else if (c && (/[\w\\|-]/.test(c) || c > "\x7f")) {
        if (c === "|") i++;
        const name = word().toLowerCase();
        tests.push((n) => n.localName === name || n.localName.toLowerCase() === name);
      } else return tests.length ? tests : bad();
    }
  };
  const attribute = () => {
    i++;
    space();
    const name = word().toLowerCase();
    let full = name;
    if (text[i] === ":") {
      i++;
      full += ":" + word();
    }
    space();
    if (text[i] === "]") {
      i++;
      return (n) => n._a.has(full);
    }
    const op = text[i] === "=" ? "" : text[i++];
    if (text[i++] !== "=") bad();
    space();
    let value;
    if (text[i] === '"' || text[i] === "'") {
      const q = text[i++];
      value = "";
      for (; i < text.length && text[i] !== q; i++) value += text[i] === "\\" ? text[++i] : text[i];
      i++;
    } else value = word();
    space();
    let fold = false;
    if (/[is]/i.test(text[i] || "")) {
      fold = /i/i.test(text[i]);
      i++;
      space();
    }
    if (text[i++] !== "]") bad();
    if (fold) value = value.toLowerCase();
    const test =
      {
        "": (v) => v === value,
        "~": (v) => v.split(/\s+/).includes(value),
        "|": (v) => v === value || v.startsWith(value + "-"),
        "^": (v) => value && v.startsWith(value),
        $: (v) => value && v.endsWith(value),
        "*": (v) => value && v.includes(value),
      }[op] || bad();
    return (n) => {
      const v = n._a.get(full);
      return v !== undefined && !!test(fold ? v.toLowerCase() : v);
    };
  };
  const list = [];
  do {
    space();
    const steps = [{ tests: null, join: "" }];
    if (/[>+~]/.test(text[i] || "")) {
      steps[0].tests = [(n) => n === scope.node];
    } else steps[0].tests = compound();
    for (;;) {
      const gap = space(),
        c = text[i];
      if (!c || c === ",") break;
      let join = " ";
      if (/[>+~]/.test(c)) {
        join = c;
        i++;
        space();
      } else if (!gap) bad();
      steps.push({ tests: compound(), join });
    }
    list.push(steps);
  } while (text[i++] === ",");
  if (chains.size > 2000) chains.clear();
  chains.set(text, list);
  return list;
}
const scope = { node: null };

function nth(text) {
  text = text
    .trim()
    .toLowerCase()
    .split(/\s+of\s+/)[0];
  if (text === "odd") return [2, 1];
  if (text === "even") return [2, 0];
  const m = /^([+-]?\d*)n\s*([+-]\s*\d+)?$/.exec(text);
  if (m)
    return [
      m[1] === "" || m[1] === "+" ? 1 : m[1] === "-" ? -1 : +m[1],
      m[2] ? +m[2].replace(/\s/g, "") : 0,
    ];
  return [0, parseInt(text, 10) || 0];
}
function place(n, back, same) {
  let at = 1;
  for (let m = n; (m = back ? m.nextElementSibling : m.previousElementSibling);)
    if (!same || m.localName === n.localName) at++;
  return at;
}
// States that nothing on a page at rest is in.
const STATES =
  /^(-(webkit|moz|ms)-.*|hover|active|visited|target(-within)?|placeholder-shown|autofill|indeterminate|(in)?valid|user-(in)?valid|(in|out-of)-range|read-(only|write)|default|fullscreen|modal|open|popover-open|picture-in-picture|playing|paused|current|past|future|state|lang|dir|host(-context)?|before|after|first-line|first-letter)$/;
function pseudo(name, args) {
  const count = (back, same) => {
    const [a, b] = nth(args || "1");
    return (n) => {
      const at = place(n, back, same) - b;
      return a ? at % a === 0 && at / a >= 0 : at === 0;
    };
  };
  switch (name) {
    case "not": {
      const l = parseSelector(args);
      return (n) => !l.some((s) => check(n, s, s.length - 1));
    }
    case "is":
    case "where":
    case "matches":
    case "-webkit-any": {
      const l = parseSelector(args);
      return (n) => l.some((s) => check(n, s, s.length - 1));
    }
    case "has": {
      const l = args;
      return (n) => select(n, l, true).length > 0;
    }
    case "first-child":
      return (n) => !n.previousElementSibling;
    case "last-child":
      return (n) => !n.nextElementSibling;
    case "only-child":
      return (n) => !n.previousElementSibling && !n.nextElementSibling;
    case "first-of-type":
      return (n) => place(n, false, true) === 1;
    case "last-of-type":
      return (n) => place(n, true, true) === 1;
    case "nth-child":
      return count(false, false);
    case "nth-last-child":
      return count(true, false);
    case "nth-of-type":
      return count(false, true);
    case "nth-last-of-type":
      return count(true, true);
    case "root":
      return (n) => n === document.documentElement;
    case "scope":
      return (n) => n === scope.node;
    case "empty":
      return (n) => !n.firstChild;
    case "checked":
      return (n) => !!n.checked || !!n.selected;
    case "disabled":
      return (n) => n.hasAttribute("disabled");
    case "enabled":
      return (n) =>
        /^(input|button|select|textarea|option)$/.test(n.localName) && !n.hasAttribute("disabled");
    case "focus":
    case "focus-within":
    case "focus-visible":
      return (n) => n === active;
    case "defined":
      return (n) => !n.localName.includes("-") || hooked.has(n.localName);
    case "link":
    case "any-link":
      return (n) => n.localName === "a" && n.hasAttribute("href");
    case "required":
    case "optional":
      return (n) => n.hasAttribute("required") === (name === "required");
    default:
      // Libraries add names of their own, such as `:visible`, and take over
      // only when the browser says that it does not know one.
      return STATES.test(name) ? () => false : null;
  }
}
function check(n, steps, at) {
  const step = steps[at];
  for (const test of step.tests) if (!test(n)) return false;
  if (at === 0) return true;
  switch (step.join) {
    case ">": {
      const p = n.parentNode;
      return !!p && p.nodeType === ELEMENT && check(p, steps, at - 1);
    }
    case "+": {
      const p = n.previousElementSibling;
      return !!p && check(p, steps, at - 1);
    }
    case "~":
      for (let p = n.previousElementSibling; p; p = p.previousElementSibling)
        if (check(p, steps, at - 1)) return true;
      return false;
    default:
      for (let p = n.parentNode; p && p.nodeType === ELEMENT; p = p.parentNode)
        if (check(p, steps, at - 1)) return true;
      return false;
  }
}
function matches(n, selector) {
  const outer = scope.node;
  scope.node = n;
  try {
    return parseSelector(selector).some((s) => check(n, s, s.length - 1));
  } finally {
    scope.node = outer;
  }
}
function select(root, selector, one) {
  const list = parseSelector(selector),
    out = [],
    outer = scope.node;
  scope.node = root;
  const visit = (p) => {
    for (let n = p.firstChild; n; n = n.nextSibling) {
      if (n.nodeType !== ELEMENT) continue;
      if (list.some((s) => check(n, s, s.length - 1))) {
        out.push(n);
        if (one) return true;
      }
      if (n.firstChild && visit(n)) return true;
    }
    return false;
  };
  try {
    visit(root);
  } finally {
    scope.node = outer;
  }
  return out;
}
