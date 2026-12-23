"use strict";
const field = document.getElementById("field");
const form = field.parentElement;
const out = document.getElementById("out");

function check(ok) {
    if (!ok) throw Error("synthetic event mismatch");
}

function constructors() {
    const key = new KeyboardEvent("keyup");
    check(key instanceof UIEvent && key instanceof Event && !(key instanceof InputEvent));
    check(!key.bubbles && !key.cancelable && !key.repeat && !key.isComposing);
    check(key.key === "" && key.code === "" && key.location === 0);
    check(!key.ctrlKey && !key.altKey && !key.metaKey && !key.shiftKey);
    const input = new InputEvent("input");
    check(input instanceof UIEvent && input instanceof Event && !(input instanceof KeyboardEvent));
    check(input.inputType === "" && input.data === null && !input.isComposing);
    check(input.detail === 0 && input.view === null && input.isTrusted === false);
    check(new InputEvent("input", { data: "" }).data === "");
    check(new InputEvent("input", { data: null }).data === null);
    const converted = new InputEvent("input", { data: 0, inputType: 4, isComposing: 1 });
    check(converted.data === "0" && converted.inputType === "4" && converted.isComposing === true);

    const init = { key: "1", code: "Numpad1", location: 3, detail: 1, isComposing: true,
        altKey: true, metaKey: true, ctrlKey: true, isTrusted: true };
    const down = new KeyboardEvent("keydown", init);
    init.key = "2";
    check(down.key === "1" && down.code === "Numpad1" && down.location === 3);
    check(down.detail === 1 && down.isComposing && down.altKey && down.metaKey && down.ctrlKey);
    check(down.getModifierState("Alt") && down.getModifierState("Meta"));
    check(down.getModifierState("Control") && !down.getModifierState("Shift"));
    check(!down.getModifierState("alt") && !down.getModifierState("toString"));
    check(!Reflect.set(down, "key", "2") && !Reflect.set(input, "data", "x"));
    check(!Reflect.set(down, "isTrusted", true) && down.isTrusted === false);
}

let phases = "";
function observe(event, node, phase) {
    check(event.currentTarget === node && event.target === field);
    check(event.eventPhase === phase && event.isTrusted === false);
    phases += phase;
}

for (const type of ["keydown", "beforeinput", "input", "keyup"]) {
    form.addEventListener(type, event => observe(event, form, 1), true);
    form.addEventListener(type, event => observe(event, form, 3));
}

function dispatch(event) {
    const before = field.value;
    phases = "";
    const allowed = field.dispatchEvent(event);
    check(phases === "123" && event.target === field && event.currentTarget === null);
    check(event.eventPhase === 0 && allowed === !event.defaultPrevented);
    // Only the explicit edit between events may write the live value.
    check(field.value === before && field.getAttribute("value") === "s");
    return allowed;
}

function mark(letter) {
    out.textContent += letter;
}

field.addEventListener("keydown", event => {
    observe(event, field, 2);
    check(event instanceof KeyboardEvent && event.cancelable);
    mark("K");
    if (event.key === "Enter") event.preventDefault();
    if (event.key === "A") {
        check(event.code === "KeyA" && event.repeat && event.shiftKey);
        check(event.getModifierState("Shift") && !event.getModifierState("Control"));
        queueMicrotask(() => {
            mark("m");
            Promise.resolve().then(() => mark("p"));
        });
        setTimeout(mark, 0, "Z");
    }
});

field.addEventListener("beforeinput", event => {
    observe(event, field, 2);
    check(event instanceof InputEvent && event.inputType === "insertText");
    check(event.cancelable && field.value === "s");
    mark("B");
    if (event.data === "x") event.preventDefault();
    else if (event.data === "A") Promise.resolve().then(() => mark("q"));
});

field.addEventListener("input", event => {
    observe(event, field, 2);
    check(event instanceof InputEvent && event.inputType === "insertText" && !event.cancelable);
    check(event.data === "A" && event.isComposing && field.value === "sA");
    event.preventDefault();
    mark("I");
});

field.addEventListener("keyup", event => {
    observe(event, field, 2);
    check(event instanceof KeyboardEvent && !event.repeat);
    if (event.key === "A") check(event.code === "KeyA" && event.shiftKey);
    mark("U");
});

function insert(data) {
    const edit = { data, inputType: "insertText", bubbles: true, isComposing: true };
    const before = new InputEvent("beforeinput", { ...edit, cancelable: true });
    if (!dispatch(before)) return;
    field.value += before.data;
    check(dispatch(new InputEvent("input", edit)));
}

function press(key, code) {
    const keyboard = { key, code, bubbles: true, cancelable: true, shiftKey: key === "A" };
    const down = new KeyboardEvent("keydown", { ...keyboard, repeat: key === "A" });
    if (dispatch(down)) insert(key);
    check(dispatch(new KeyboardEvent("keyup", keyboard)));
}

function blocked() {
    out.textContent = "";
    press("Enter", "Enter");
    press("x", "KeyX");
    // A full replacement includes the initial "s". Refusing 8,193 bytes
    // must leave both the value and capacity for the next edit intact.
    let refused = false;
    try { insert("a".repeat(8192)); }
    catch (error) { refused = error instanceof TypeError; }
    check(refused);
    check(field.value === "s");
}

function start() {
    out.textContent = "";
    setTimeout(mark, 9, "L");
    setTimeout(() => {
        mark("T");
        setTimeout(mark, 0, "N");
        setTimeout(mark, 7, "D");
        Promise.resolve().then(() => {
            clearTimeout(cancelled);
            mark("a");
            queueMicrotask(() => mark("b"));
            setTimeout(mark, 7, "E");
        });
    }, 2);
    const cancelled = setTimeout(mark, 2, "X");
    setTimeout(mark, 2, "P");
    press("A", "KeyA");
    check(out.textContent === "KBIU" && field.value === "sA");
}

constructors();
check(field.value === "s");
