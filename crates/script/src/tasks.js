((limit, reject, resize) => {
    "use strict";
    // Bind the operations at bootstrap. Prototype changes in a callback
    // must not expose the queue or let a script release a slot twice.
    const timers = Object.create(null);
    timers.length = 0;
    const splice = Array.prototype.splice.bind(timers);
    let head = 0;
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
        // Timer bursts often share one deadline. Appending preserves
        // registration order without scanning or shifting earlier entries.
        const tail = timers.length;
        resizeTimers(tail - head + 1);
        const entry = { id: ++serial, callback, due };
        if (tail === head || timers[tail - 1].due <= due) {
            timers[tail] = entry;
            timers.length++;
        } else {
            let start = head;
            let end = tail;
            while (start < end) {
                const mid = (start + end) >> 1;
                if (timers[mid].due <= due) start = mid + 1;
                else end = mid;
            }
            splice(start, 0, entry);
        }
        return serial;
    };
    globalThis.clearTimeout = id => {
        for (let i = head; i < timers.length; i++) {
            if (timers[i].id !== id) continue;
            splice(i, 1);
            resizeTimers(timers.length - head);
            pending--;
            return;
        }
    };
    // Virtual time advances only between tasks, independent of host load.
    return () => {
        if (head === timers.length) return false;
        if (++turns > limit) {
            reject(true);
            throw new RangeError("timer turns");
        }
        // Release the callback before invoking it. Consumed indices are
        // bounded by the turn limit, and draining never moves the suffix.
        const next = timers[head];
        delete timers[head++];
        resizeTimers(timers.length - head);
        pending--;
        now = next.due;
        apply(next.callback, globalThis, []);
        return true;
    };
})
