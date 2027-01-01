// Elements with a style of their own, in HTML and in drawings.
class HTMLElement extends Element {
  constructor() {
    return construct(new.target);
  }
  get style() {
    return styleOf(this);
  }
  set style(v) {
    this.setAttribute("style", v);
  }
  get dataset() {
    return this._data || (this._data = dataOf(this));
  }
  get innerText() {
    return this.textContent;
  }
  set innerText(v) {
    this.textContent = v;
  }
  get outerText() {
    return this.textContent;
  }
  get offsetWidth() {
    return this.clientWidth;
  }
  get offsetHeight() {
    return this.clientHeight;
  }
  get offsetTop() {
    return 0;
  }
  get offsetLeft() {
    return 0;
  }
  get offsetParent() {
    return isShown(this) ? document.body : null;
  }
  get isContentEditable() {
    return false;
  }
  click() {
    fire(this, new MouseEvent("click", { bubbles: true, cancelable: true, composed: true }));
  }
  focus() {
    if (active !== this) {
      active = this;
      fire(this, new eventKinds.FocusEvent("focus"));
      fire(this, new eventKinds.FocusEvent("focusin", { bubbles: true }));
    }
  }
  blur() {
    if (active === this) {
      active = null;
      fire(this, new eventKinds.FocusEvent("blur"));
    }
  }
  attachInternals() {
    return {
      setFormValue() {},
      setValidity() {},
      states: new Set(),
      shadowRoot: this._shadow || null,
      form: null,
    };
  }
  showPopover() {}
  hidePopover() {}
  togglePopover() {}
}
let active = null;
class SVGElement extends Element {
  get style() {
    return styleOf(this);
  }
  set style(v) {
    this.setAttribute("style", v);
  }
  get dataset() {
    return this._data || (this._data = dataOf(this));
  }
  get className() {
    const el = this;
    return {
      get baseVal() {
        return el._a.get("class") || "";
      },
      set baseVal(v) {
        el.setAttribute("class", v);
      },
      get animVal() {
        return this.baseVal;
      },
      toString() {
        return this.baseVal;
      },
    };
  }
  set className(v) {
    this.setAttribute("class", v);
  }
  getBBox() {
    return new DOMRect(0, 0, 100, 20);
  }
  getComputedTextLength() {
    return 50;
  }
  getTotalLength() {
    return 100;
  }
  getPointAtLength() {
    return { x: 0, y: 0 };
  }
  get ownerSVGElement() {
    return this.parentElement && this.parentElement.closest("svg");
  }
  createSVGPoint() {
    return {
      x: 0,
      y: 0,
      matrixTransform() {
        return this;
      },
    };
  }
  getScreenCTM() {
    return {
      a: 1,
      b: 0,
      c: 0,
      d: 1,
      e: 0,
      f: 0,
      inverse() {
        return this;
      },
    };
  }
  focus() {}
  blur() {}
}
