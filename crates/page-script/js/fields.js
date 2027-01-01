// Form controls.
const field = {
  get form() {
    return this.closest("form");
  },
  get labels() {
    return this.id ? document.querySelectorAll(`label[for="${this.id}"]`) : new NodeList();
  },
  checkValidity() {
    return true;
  },
  reportValidity() {
    return true;
  },
  setCustomValidity() {},
  get validity() {
    return { valid: true };
  },
  get validationMessage() {
    return "";
  },
  get willValidate() {
    return true;
  },
  select() {},
  setSelectionRange() {},
};
const withValue = { ...Object.getOwnPropertyDescriptors(field) };
const value = {
  get value() {
    return (
      this._value ??
      this._a.get("value") ??
      (this.type === "checkbox" || this.type === "radio" ? "on" : "")
    );
  },
  set value(v) {
    this._value = v === null ? "" : String(v);
    if (this.type !== "password") this._a.set("value", this._value);
  },
  get defaultValue() {
    return this._a.get("value") || "";
  },
  set defaultValue(v) {
    this.setAttribute("value", v);
  },
};
const fields = (own) =>
  Object.defineProperties({}, { ...withValue, ...Object.getOwnPropertyDescriptors(own) });
const Input = kind(
  ["input"],
  "HTMLInputElement",
  fields({
    ...{},
    get checked() {
      return this._checked ?? this._a.has("checked");
    },
    set checked(v) {
      this._checked = !!v;
      if (v) this._a.set("checked", "");
      else this._a.delete("checked");
      restyle(this);
    },
    get type() {
      return (this._a.get("type") || "text").toLowerCase();
    },
    set type(v) {
      this.setAttribute("type", v);
    },
    get files() {
      return [];
    },
    get valueAsNumber() {
      return parseFloat(this.value);
    },
    indeterminate: false,
    stepUp() {},
    stepDown() {},
  }),
);
Object.defineProperties(Input.prototype, Object.getOwnPropertyDescriptors(value));
reflect(
  Input,
  ["name", "placeholder", "autocomplete", "pattern", "min", "max", "step", "accept", "inputMode"],
  ["disabled", "required", "readOnly", "multiple", "defaultChecked"],
  ["maxLength", "size"],
);
const Button = kind(
  ["button"],
  "HTMLButtonElement",
  fields({
    get type() {
      return this._a.get("type") || "submit";
    },
    set type(v) {
      this.setAttribute("type", v);
    },
  }),
);
reflect(Button, ["name", "value"], ["disabled"]);
const Area_ = kind(
  ["textarea"],
  "HTMLTextAreaElement",
  fields({
    get value() {
      return this._value ?? this.textContent;
    },
    set value(v) {
      this._value = String(v);
      clear(this);
      if (v) insert(this, newText(v), null);
    },
    type: "textarea",
  }),
);
reflect(
  Area_,
  ["name", "placeholder"],
  ["disabled", "required", "readOnly"],
  ["rows", "cols", "maxLength"],
);
const Select = kind(
  ["select"],
  "HTMLSelectElement",
  fields({
    get options() {
      return this.getElementsByTagName("option");
    },
    get length() {
      return this.options.length;
    },
    type: "select-one",
    get selectedIndex() {
      const i = this.options.findIndex((o) => o.selected);
      return i < 0 && this.options.length ? 0 : i;
    },
    set selectedIndex(i) {
      this.options.forEach((o, at) => {
        o.selected = at === i;
      });
    },
    get selectedOptions() {
      const o = this.options[this.selectedIndex];
      return o ? [o] : [];
    },
    get value() {
      const o = this.options[this.selectedIndex];
      return o ? o.value : "";
    },
    set value(v) {
      this.selectedIndex = this.options.findIndex((o) => o.value === String(v));
    },
    add(o) {
      insert(this, o, null);
    },
  }),
);
reflect(Select, ["name"], ["disabled", "required", "multiple"]);
const Option_ = kind(["option"], "HTMLOptionElement", {
  get value() {
    return this._a.get("value") ?? this.text;
  },
  set value(v) {
    this.setAttribute("value", v);
  },
  get text() {
    return this.textContent.trim();
  },
  set text(v) {
    this.textContent = v;
  },
  get selected() {
    return this._a.has("selected");
  },
  set selected(v) {
    this.toggleAttribute("selected", !!v);
  },
  get index() {
    return this.parentNode ? [...this.parentNode.children].indexOf(this) : 0;
  },
});
reflect(Option_, ["label"], ["disabled", "defaultSelected"]);
function Option(text, v, _, selected) {
  const el = make("option");
  if (text) el.textContent = text;
  if (v !== undefined) el.value = v;
  if (selected) el.selected = true;
  return el;
}
const Form = kind(["form"], "HTMLFormElement", {
  get elements() {
    return listOf(
      under(this, (n) => /^(input|select|textarea|button|fieldset|output)$/.test(n.localName)),
      HTMLCollection,
    );
  },
  get length() {
    return this.elements.length;
  },
  submit() {},
  requestSubmit() {},
  reset() {},
  checkValidity() {
    return true;
  },
  reportValidity() {
    return true;
  },
});
links(Form, "action");
reflect(Form, ["method", "name", "target", "enctype"], ["noValidate"]);
reflect(
  kind(["label"], "HTMLLabelElement", {
    get control() {
      return this.htmlFor
        ? document.getElementById(this.htmlFor)
        : this.querySelector("input,select,textarea,button");
    },
  }),
  ["htmlFor:for"],
);
