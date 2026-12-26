(() => {
    "use strict";
    // Walk everything a script can reach from its global object by name,
    // prototype, accessor or symbol. A constructor that was only hidden
    // would still turn up here.
    const seen = new Set(), names = new Set(), queue = [globalThis];
    const kinds = [function () {}, function* () {}, async function () {}, async function* () {}, () => {}];
    queue.push(...kinds, [].values(), new Map().entries(), "".matchAll, Error().stack);
    while (queue.length) {
        const value = queue.pop();
        if (value === null || (typeof value !== "object" && typeof value !== "function")
            || seen.has(value)) continue;
        seen.add(value);
        if (typeof value === "function") names.add(String(value.name));
        queue.push(Object.getPrototypeOf(value));
        for (const key of Reflect.ownKeys(value)) {
            const slot = Reflect.getOwnPropertyDescriptor(value, key);
            queue.push(slot.value, slot.get, slot.set);
        }
    }
    for (const name of ["eval", "Function", "GeneratorFunction", "AsyncFunction",
                        "AsyncGeneratorFunction", "SharedArrayBuffer", "Atomics", "WeakRef",
                        "FinalizationRegistry", "Proxy", "RegExp", "Date", "captureStackTrace"]) {
        if (names.has(name) || name in globalThis) throw Error(name);
    }
    for (const kind of kinds) {
        if (typeof kind.constructor === "function" && kind.constructor !== Object) throw Error("constructor");
    }
    for (const name of ["prepareStackTrace", "stackTraceLimit"]) if (name in Error) throw Error(name);
    // Strings that look like code stay strings.
    for (const run of [() => eval("1"), () => new Function("return 1"), () => (() => {}).constructor("return 1")()]) {
        let refused = false;
        try { run(); } catch { refused = true; }
        if (!refused) throw Error("code from a string");
    }
    return Object.getOwnPropertyNames(globalThis).sort().join(" ");
})()
