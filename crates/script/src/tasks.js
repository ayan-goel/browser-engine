((limit, reject, resize) => {
    "use strict";
    // Bind the operations at bootstrap. Prototype changes in a callback
    // must not expose the queue or let a script release a slot twice.
    const timers = Object.create(null);
    timers.length = 0;
    const splice = Array.prototype.splice.bind(timers);
    const findIndex = Array.prototype.findIndex.bind(timers);
    const shift = Array.prototype.shift.bind(timers);
    const apply = Reflect.apply;
    const safeInteger = Number.isSafeInteger;
    const max = Math.max;
    function resizeTimers(count) {
        if (!resize(count)) throw new RangeError("task capacity");
    }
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
    const then = Function.prototype.call.bind(Promise.prototype.then);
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
        return then(this, reaction(ok, false), reaction(failed, true));
    };
    const enqueue = Promise.prototype.then.bind(Promise.resolve());
    globalThis.queueMicrotask = callback => {
        enqueue(callback);
    };
    globalThis.setTimeout = (callback, delay = 0) => {
        if (typeof callback !== "function" || !safeInteger(delay)) {
            throw new TypeError("timer");
        }
        reserve(true);
        const due = now + max(0, delay);
        // Insert after equal deadlines. The bounded array trades shifts for
        // avoiding a full timer scan and per-entry allocation on every tick.
        let start = 0;
        let end = timers.length;
        while (start < end) {
            const mid = (start + end) >> 1;
            if (timers[mid].due <= due) start = mid + 1;
            else end = mid;
        }
        resizeTimers(timers.length + 1);
        splice(start, 0, { id: ++serial, callback, due });
        return serial;
    };
    globalThis.clearTimeout = id => {
        const index = findIndex(timer => timer.id === id);
        if (index < 0) return;
        splice(index, 1);
        resizeTimers(timers.length);
        pending--;
    };
    // Virtual time advances only between tasks, independent of host load.
    return () => {
        if (!timers.length) return false;
        if (++turns > limit) {
            reject(true);
            throw new RangeError("timer turns");
        }
        const next = shift();
        resizeTimers(timers.length);
        pending--;
        now = next.due;
        apply(next.callback, globalThis, []);
        return true;
    };
})
