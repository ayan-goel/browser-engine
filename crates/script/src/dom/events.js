(() => {
    "use strict";
    class UIEvent extends Event {
        constructor(type, init) {
            super(type, init ?? {});
            Object.defineProperties(this, {
                detail: { value: init?.detail | 0 },
                view: { value: null }
            });
        }
    }

    class KeyboardEvent extends UIEvent {
        constructor(type, init) {
            super(type, init);
            const { key = "", code = "" } = init ?? {};
            Object.defineProperties(this, {
                key: { value: String(key) },
                code: { value: String(code) },
                location: { value: init?.location >>> 0 },
                altKey: { value: !!init?.altKey },
                ctrlKey: { value: !!init?.ctrlKey },
                metaKey: { value: !!init?.metaKey },
                shiftKey: { value: !!init?.shiftKey },
                repeat: { value: !!init?.repeat },
                isComposing: { value: !!init?.isComposing }
            });
        }
        getModifierState(name) {
            switch (String(name)) {
                case "Alt": return this.altKey;
                case "Control": return this.ctrlKey;
                case "Meta": return this.metaKey;
                case "Shift": return this.shiftKey;
                default: return false;
            }
        }
    }

    class InputEvent extends UIEvent {
        constructor(type, init) {
            super(type, init);
            const { data, inputType = "" } = init ?? {};
            Object.defineProperties(this, {
                data: { value: data == null ? null : String(data) },
                inputType: { value: String(inputType) },
                isComposing: { value: !!init?.isComposing }
            });
        }
    }

    globalThis.UIEvent = UIEvent;
    globalThis.KeyboardEvent = KeyboardEvent;
    globalThis.InputEvent = InputEvent;
})()
