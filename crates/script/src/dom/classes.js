(node => {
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

    function edit(values, add) {
        // Conversion can run script. Validate the full batch before reading
        // the attribute, then charge only the final serialized mutation.
        const names = values.map(String).map(validate);
        const before = node.className;
        const current = tokens(before);
        for (const name of names) {
            if (add) current.add(name);
            else current.delete(name);
        }
        const text = [...current].join(" ");
        if (text !== before) node.className = text;
    }

    return {
        contains(value) {
            const name = String(value);
            return tokens(node.className).has(name);
        },
        add(...values) { edit(values, true); },
        remove(...values) { edit(values, false); },
        toggle(value, force) {
            const name = validate(String(value));
            const current = tokens(node.className);
            const present = current.has(name);
            const wanted = force === undefined ? !present : !!force;
            if (present !== wanted) {
                if (wanted) current.add(name);
                else current.delete(name);
                node.className = [...current].join(" ");
            }
            return wanted;
        }
    };
})
