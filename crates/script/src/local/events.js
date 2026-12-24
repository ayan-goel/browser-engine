(wrap => {
    "use strict";
    // Bind the constructors before any page script can replace them.
    const { Event, InputEvent } = globalThis;
    return (kind, index, text) => {
        const node = wrap(index);
        if (kind === "click") {
            node.dispatchEvent(new Event("click", { bubbles: true, cancelable: true }));
            return;
        }
        const data = text ?? null;
        const inputType = data === null ? "deleteContentBackward" : "insertText";
        const init = { bubbles: true, cancelable: true, data, inputType };
        if (!node.dispatchEvent(new InputEvent("beforeinput", init))) return;
        // Read after the event, since a handler may have set the value.
        const before = node.value;
        node.value = data === null ? Array.from(before).slice(0, -1).join("") : before + data;
        node.dispatchEvent(new InputEvent("input", { ...init, cancelable: false }));
    };
})
