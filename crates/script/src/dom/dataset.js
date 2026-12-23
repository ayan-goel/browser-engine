(() => {
    "use strict";
    // Only this binding needs property traps. Remove the constructor before
    // any fixture source runs and keep the empty target free of shadow keys.
    const DataProxy = globalThis.Proxy;
    delete globalThis.Proxy;

    function lower(c) { return c >= "a" && c <= "z"; }
    function attribute(key) {
        if (typeof key !== "string") return;
        let name = "data-";
        for (let i = 0; i < key.length; i++) {
            const c = key[i];
            if (c === "-" && lower(key[i + 1])) return;
            name += c >= "A" && c <= "Z" ? "-" + c.toLowerCase() : c;
        }
        return name;
    }

    function property(name) {
        let key = "";
        for (let i = 0; i < name.length; i++) {
            key += name[i] === "-" && lower(name[i + 1]) ? name[++i].toUpperCase() : name[i];
        }
        return key;
    }

    return (api, id) => {
        function read(key) {
            const name = attribute(key);
            if (name !== undefined) return api.get(id(), name);
        }
        return new DataProxy(Object.create(null), {
            get(_, key) { return read(key); },
            has(_, key) { return read(key) !== undefined; },
            ownKeys() { return api.get(id(), undefined).map(property); },
            getOwnPropertyDescriptor(_, key) {
                const value = read(key);
                if (value !== undefined) {
                    return {value, enumerable: true, configurable: true, writable: true};
                }
            },
            set(_, key, value) {
                const name = attribute(key);
                if (name === undefined) throw new SyntaxError("invalid dataset key");
                api.set(id(), name, String(value));
                return true;
            },
            deleteProperty(_, key) {
                const name = attribute(key);
                if (name !== undefined) api.set(id(), name, undefined);
                return true;
            },
            defineProperty() { return false; },
            preventExtensions() { return false; },
            setPrototypeOf() { return false; }
        });
    };
})()
