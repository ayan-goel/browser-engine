((limit, reject) => {
    "use strict";
    const timers = [];
    let pending = 0;
    let serial = 0;
    let turns = 0;
    let now = 0;

    // Charge a reaction before registration, even on an unsettled promise.
    // Rust remembers rejection even if the script catches the exception.
    function reserve(timer) {
        if (pending >= limit) {
            reject(timer);
            throw new RangeError("task capacity");
        }
        pending++;
    }
    const then = Promise.prototype.then;
    function reaction(handler, propagate) {
        return value => {
            pending--;
            if (typeof handler === "function") return handler(value);
            if (propagate) throw value;
            return value;
        };
    }
    Promise.prototype.then = function (ok, failed) {
        reserve(false);
        return then.call(this, reaction(ok, false), reaction(failed, true));
    };
    globalThis.queueMicrotask = callback => {
        Promise.resolve().then(callback);
    };
    globalThis.setTimeout = (callback, delay = 0) => {
        if (typeof callback !== "function" || !Number.isSafeInteger(delay)) {
            throw new TypeError("timer");
        }
        reserve(true);
        const due = now + Math.max(0, delay);
        // Insert after equal deadlines. The bounded array trades shifts for
        // avoiding a full timer scan and per-entry allocation on every tick.
        let start = 0;
        let end = timers.length;
        while (start < end) {
            const mid = (start + end) >> 1;
            if (timers[mid].due <= due) start = mid + 1;
            else end = mid;
        }
        timers.splice(start, 0, { id: ++serial, callback, due });
        return serial;
    };
    globalThis.clearTimeout = id => {
        const index = timers.findIndex(timer => timer.id === id);
        if (index < 0) return;
        timers.splice(index, 1);
        pending--;
    };
    // Virtual time advances only between tasks, independent of host load.
    return () => {
        if (!timers.length) return false;
        if (++turns > limit) {
            reject(true);
            throw new RangeError("timer turns");
        }
        const next = timers.shift();
        pending--;
        now = next.due;
        next.callback.call(globalThis);
        return true;
    };
})
