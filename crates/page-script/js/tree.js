// Every change to the tree goes through the functions here.
function init(node, type, name) {
  node.nodeType = type;
  node.nodeName = name;
  node.parentNode =
    node.firstChild =
    node.lastChild =
    node.nextSibling =
    node.previousSibling =
      null;
  return node;
}
const newText = (data) => new Text(data);
const asNode = (v) => (v instanceof Node ? v : newText(v));
function changed(parent) {
  parent._list = parent._kids = null;
}
function walk(root, visit) {
  for (let n = root.firstChild; n; n = n.nextSibling) {
    visit(n);
    if (n.firstChild) walk(n, visit);
  }
}
function under(root, test) {
  const out = [];
  walk(root, (n) => {
    if (n.nodeType === ELEMENT && test(n)) out.push(n);
  });
  return out;
}
function byId(root, id) {
  id = String(id);
  const seek = (p) => {
    for (let n = p.firstChild; n; n = n.nextSibling) {
      if (n.nodeType !== ELEMENT) continue;
      if (n._a.get("id") === id) return n;
      const found = n.firstChild && seek(n);
      if (found) return found;
    }
    return null;
  };
  return seek(root);
}

function link(parent, node, before) {
  const prev = before ? before.previousSibling : parent.lastChild;
  node.parentNode = parent;
  node.previousSibling = prev;
  node.nextSibling = before;
  if (prev) prev.nextSibling = node;
  else parent.firstChild = node;
  if (before) before.previousSibling = node;
  else parent.lastChild = node;
  changed(parent);
  restyle(parent);
}
function unlink(node) {
  const parent = node.parentNode,
    { previousSibling: prev, nextSibling: next } = node;
  if (prev) prev.nextSibling = next;
  else parent.firstChild = next;
  if (next) next.previousSibling = prev;
  else parent.lastChild = prev;
  node.parentNode = node.previousSibling = node.nextSibling = null;
  changed(parent);
  restyle(parent);
}
function insert(parent, node, before) {
  if (!(node instanceof Node)) throw new TypeError("parameter 1 is not of type 'Node'.");
  if (node.contains(parent))
    wrong("The new child element contains the parent.", "HierarchyRequestError");
  if (parent._content) parent = parent._content === parent ? parent : parent;
  const nodes = node.nodeType === FRAGMENT ? [...node.childNodes] : [node];
  if (before === node) before = node.nextSibling;
  for (const n of nodes) {
    if (n.parentNode) detach(n);
    link(parent, n, before);
  }
  if (watchers.size && nodes.length)
    record({
      type: "childList",
      target: parent,
      addedNodes: listOf(nodes),
      nextSibling: before,
      previousSibling: nodes[0].previousSibling,
    });
  const live = parent.isConnected;
  for (const n of nodes) if (live) connected(n);
}
function detach(node) {
  const parent = node.parentNode,
    live = hooked.size && parent.isConnected;
  const { previousSibling, nextSibling } = node;
  unlink(node);
  if (watchers.size)
    record({
      type: "childList",
      target: parent,
      removedNodes: listOf([node]),
      previousSibling,
      nextSibling,
    });
  if (live) disconnected(node);
}
function clear(parent) {
  while (parent.firstChild) detach(parent.firstChild);
}
