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
    function insert(entry) {
        const due = entry.due;
        // Timer bursts often share one deadline. Appending preserves
        // registration order without scanning or shifting earlier entries.
        const tail = timers.length;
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
    }
    function register(callback, delay, args, repeat) {
        if (typeof callback !== "function" || !safeInteger(delay)) {
            throw new TypeError("timer");
        }
        const period = max(0, delay);
        const due = now + period;
        // Reject inexact deadlines before charging either budget. Rounding
        // could merge distinct turns or leave a positive interval stuck.
        if (!safeInteger(due)) throw new RangeError("timer deadline");
        reserve(true);
        resizeTimers(timers.length - head + 1);
        const id = ++serial;
        insert({ id, callback, args, due, period: repeat ? period : null });
        return id;
    }
    globalThis.setTimeout = (callback, delay = 0, ...args) =>
        register(callback, delay, args, false);
    globalThis.setInterval = (callback, delay = 0, ...args) =>
        register(callback, delay, args, true);
    globalThis.clearTimeout = globalThis.clearInterval = id => {
        for (let i = head; i < timers.length; i++) {
            if (timers[i].id !== id) continue;
            splice(i, 1);
            resizeTimers(timers.length - head);
            pending--;
            return;
        }
    };
    // Virtual time advances only between tasks, independent of host load.
    // A local file instead passes elapsed real time, which never runs back.
    return (clock, peek) => {
        if (clock !== undefined) now = max(now, clock);
        const empty = head === timers.length;
        if (peek) return empty ? -1 : max(0, timers[head].due - now);
        if (empty || (clock !== undefined && timers[head].due > now)) return false;
        if (++turns > limit) {
            reject(true);
            throw new RangeError("timer turns");
        }
        const next = timers[head];
        now = max(now, next.due);
        if (next.period === null) {
            // A one-shot frees its slot before the callback can enqueue work.
            delete timers[head++];
            resizeTimers(timers.length - head);
            pending--;
        }
        apply(next.callback, globalThis, next.args);
        // INVARIANT: new deadlines cannot precede now. An interval stays
        // charged at the head unless cleared, even if the callback adds a
        // timer for the same instant. Reinsert it behind those peers.
        if (timers[head] === next) {
            next.due = now + next.period;
            if (!safeInteger(next.due)) {
                reject(true);
                throw new RangeError("interval deadline");
            }
            delete timers[head++];
            insert(next);
        }
        return true;
    };
})
