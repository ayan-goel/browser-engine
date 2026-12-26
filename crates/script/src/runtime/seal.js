(() => {
    "use strict";
    // Strict mode turns a failed delete into a throw, which ends the VM
    // before any page source runs.
    for (const name of ["eval", "Function", "SharedArrayBuffer", "Atomics",
                        "WeakRef", "FinalizationRegistry"]) {
        delete globalThis[name];
    }
    // Every function still inherits a path to its constructor, which would
    // compile a string. The four kinds have separate prototypes.
    const kinds = [function () {}, function* () {}, async function () {}, async function* () {}];
    for (const kind of kinds) delete Object.getPrototypeOf(kind).constructor;
    // Stack hooks hand pages the internal functions of this host and keep
    // values alive. Error.stack itself still works.
    delete Error.prepareStackTrace;
    delete Error.stackTraceLimit;
    delete Error.captureStackTrace;
})()
