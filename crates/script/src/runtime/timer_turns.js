"use strict";
let trace = "";
const state = { count: 0 };
function record(marker, shared, missing) {
    if (this !== globalThis || arguments.length !== 3 ||
        shared !== state || missing !== undefined) throw Error();
    trace += marker + shared.count;
}

const fail = () => { throw Error(); };
const cancelled = setTimeout(fail, 0);
const removed = setInterval(fail, 0);
if (cancelled === removed) throw Error();
clearTimeout(removed);
clearInterval(cancelled);
clearInterval(removed);

const repeat = setInterval(function (marker, shared) {
    if (this !== globalThis || shared !== state || arguments.length !== 2) throw Error();
    trace += marker + ++shared.count;
    if (shared.count === 1) {
        // A callback registers D before rearming. Its job registers E after
        // rearming. All three compete with the already queued C at time 4.
        setTimeout(record, 2, "D", shared, undefined);
        queueMicrotask(() => {
            trace += "M";
            setTimeout(record, 2, "E", shared, undefined);
        });
    } else {
        clearTimeout(repeat);
        clearInterval(repeat);
        Promise.resolve().then(() => { trace += "P"; });
    }
}, 2, "A", state);
setTimeout(record, 2, "B", state, undefined);
setTimeout(record, 4, "C", state, undefined);

// A zero interval must yield to peers. Its second job cancels the
// rearmed handle before a third invocation can consume another turn.
let firings = 0;
const zero = setInterval(() => {
    trace += "Z";
    queueMicrotask(() => {
        trace += "J";
        if (++firings === 2) clearInterval(zero);
    });
});
setTimeout(record, -1, "T", state, undefined);
setTimeout(() => { trace += "K"; clearInterval(peer); });
const peer = setInterval(fail);
clearTimeout(String(zero));
clearInterval(-1);
Reflect.apply = Array.prototype.splice = Number.isSafeInteger = Math.max = fail;
