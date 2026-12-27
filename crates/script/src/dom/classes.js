((api, id) => {
    "use strict";
    // Match the HTML space characters used by the engine's class selectors.
    // Nonbreaking spaces and other Unicode whitespace belong to the token.
    const spaces = " \t\n\r\f";
    function tokens(text) {
        const result = new Set();
        let start = 0;
        for (let i = 0; i <= text.length; i++) {
            if (i < text.length && !spaces.includes(text[i])) continue;
            if (start < i) result.add(text.slice(start, i));
            start = i + 1;
        }
        return result;
    }

    function validate(token) {
        if (!token) throw new SyntaxError("empty class token");
        for (const space of spaces) {
            if (token.includes(space)) {
                const error = new Error("space in class token");
                error.name = "InvalidCharacterError";
                throw error;
            }
        }
        return token;
    }

    // A page can shadow className or replace its attribute methods.
    // The token list always reflects this wrapper's native class value.
    const read = () => api.get(id(), "class") ?? "";
    const write = text => api.set(id(), "class", text);

    function edit(values, add) {
        // Conversion can run script. Validate the full batch before reading
        // the attribute, then charge only the final serialized mutation.
        const names = values.map(String).map(validate);
        const before = read();
        const current = tokens(before);
        for (const name of names) {
            if (add) current.add(name);
            else current.delete(name);
        }
        const text = [...current].join(" ");
        if (text !== before) write(text);
    }

    return {
        get length() { return tokens(read()).size; },
        get value() { return read(); },
        set value(value) { write(String(value)); },
        toString() { return read(); },
        item(index) {
            if (!arguments.length) throw new TypeError("missing class index");
            // Conversion may mutate the list before the indexed read.
            let remaining = index >>> 0;
            for (const name of tokens(read())) {
                if (remaining-- === 0) return name;
            }
            return null;
        },
        replace(value, replacement) {
            if (arguments.length < 2) throw new TypeError("missing class token");
            const from = String(value), to = String(replacement);
            if (!from || !to) throw new SyntaxError("empty class token");
            validate(from);
            validate(to);
            const before = read(), current = tokens(before);
            if (!current.has(from)) return false;
            // Rebuild in order so a collision keeps the earlier slot.
            // Commit once after validation to avoid a partial remove/add.
            const next = new Set();
            for (const token of current) next.add(token === from ? to : token);
            const text = [...next].join(" ");
            if (text !== before) write(text);
            return true;
        },
        contains(value) {
            const name = String(value);
            return tokens(read()).has(name);
        },
        add(...values) { edit(values, true); },
        remove(...values) { edit(values, false); },
        toggle(value, force) {
            const name = validate(String(value));
            const current = tokens(read());
            const present = current.has(name);
            const wanted = force === undefined ? !present : !!force;
            if (present !== wanted) {
                if (wanted) current.add(name);
                else current.delete(name);
                write([...current].join(" "));
            }
            return wanted;
        }
    };
})
