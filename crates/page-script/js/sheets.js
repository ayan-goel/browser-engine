// Style sheets that scripts write rule by rule.
class CSSStyleSheet extends Object {
  constructor() {
    super();
    this.cssRules = [];
    this.disabled = false;
    this.type = "text/css";
    this.href = null;
    this.media = { mediaText: "", length: 0 };
    this.ownerNode = null;
  }
  get rules() {
    return this.cssRules;
  }
  insertRule(text, at = 0) {
    this.cssRules.splice(at, 0, ruleOf(text, this));
    this._edited = true;
    return at;
  }
  deleteRule(at) {
    this.cssRules.splice(at, 1);
    this._edited = true;
  }
  addRule(selector, text) {
    this.insertRule(`${selector}{${text}}`, this.cssRules.length);
    return -1;
  }
  replaceSync(text) {
    this.cssRules.length = 0;
    this._whole = String(text);
    this._edited = true;
  }
  replace(text) {
    this.replaceSync(text);
    return Promise.resolve(this);
  }
  get _text() {
    return (this._whole || "") + this.cssRules.map((r) => r.cssText).join("\n");
  }
}
function ruleOf(text, sheet) {
  text = String(text);
  const at = text.indexOf("{");
  const rule = {
    cssText: text,
    type: /^\s*@media/.test(text) ? 4 : 1,
    selectorText: text.slice(0, at).trim(),
    parentStyleSheet: sheet,
    cssRules: [],
  };
  // A group starts empty and gets its rules one by one.
  rule.insertRule = (inner, i = 0) => {
    rule.cssRules.splice(i, 0, ruleOf(inner, sheet));
    rule.cssText = text.slice(0, at + 1) + rule.cssRules.map((r) => r.cssText).join("") + "}";
    sheet._edited = true;
    return i;
  };
  rule.style = {
    setProperty() {},
    getPropertyValue: () => "",
    cssText: text.slice(at + 1, text.lastIndexOf("}")),
  };
  return rule;
}
function sheetOf(el) {
  if (!el._sheet) {
    const sheet = (el._sheet = new CSSStyleSheet());
    sheet.ownerNode = el;
    if (el.localName === "link") sheet.href = el.href;
  }
  return el._sheet;
}
