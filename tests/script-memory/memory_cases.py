"""Our own small scripts for each published bug class.

They come from the public descriptions in RUSTSEC-2026-0709 and in later
upstream fixes. Each computes an answer, so a pass needs valid memory and the
right result. None tries to control freed memory.
"""

REFUSED = "TypeError: code from strings is off"

# The same scripts in a complete page. Sealing removed the names, so a page
# fails before it reaches the refusal inside the engine.
IN_PAGE = {
    "registry-unregister": "ReferenceError",
    "eval-closure-limit": "ReferenceError",
    "eval-argument-scope": "ReferenceError",
    "indirect-code": "inert,ReferenceError",
}

# name: (script, result as published, result on the patched page VM)
CASES = {
    # Clearing a collection whose first record holds the only path to an
    # iterator that keeps a deleted second record alive.
    "map-clear": ("""
        let total = 0;
        for (let round = 0; round < 50; round++) {
            const map = new Map([[1, 0], [2, 0], [3, 0]]);
            let walk = map.entries();
            walk.next(); walk.next();
            map.delete(2);
            map.set(1, { walk });
            walk = null;
            map.clear();
            collect();
            map.set('after', round);
            total += map.size + map.get('after');
        }
        result = total;""", "1275", "1275"),
    "set-clear": ("""
        let total = 0;
        for (let round = 0; round < 50; round++) {
            const set = new Set();
            // Leave the set as the only owner of the iterator.
            (() => {
                const holder = {};
                set.add(holder).add('gone').add('last');
                holder.walk = set.values();
                holder.walk.next(); holder.walk.next();
                set.delete('gone');
            })();
            set.clear();
            collect();
            total += set.add(round).size;
        }
        result = total;""", "50", "50"),
    # Unregistering frees a held value that is itself a registered target.
    "registry-unregister": ("""
        const registry = new FinalizationRegistry(() => {});
        const token = {}, anchor = {};
        let links = Array.from({ length: 8 }, () => ({}));
        registry.register(anchor, links[0], token);
        links.forEach((link, i) => registry.register(link, links[i + 1] ?? i, token));
        links = null;
        collect();
        result = [registry.unregister(token), registry.unregister(token)].join();""",
                            "true,false", "true,false"),
    # A closure made while default arguments run outlives its generator.
    "generator-prologue": ("""
        const kept = [];
        (() => {
            function* counter(first = (kept.push(() => arguments), 1), second = 2) { yield first + second; }
            for (let i = 0; i < 20; i++) {
                const steps = counter(undefined, i);
                kept[i]().steps = steps;
            }
        })();
        collect();
        result = kept.reduce((sum, read) => sum + read().steps.next().value + read().length, 0);""",
                           "250", "250"),
    "async-generator-prologue": ("""
        const kept = [];
        (() => {
            const owner = { name: 'owner' };
            async function* steps(read = (kept.push(() => this), 1)) { yield read; }
            owner.steps = steps.call(owner);
        })();
        collect();
        const owner = kept[0]();
        owner.steps.next().then(step => { result = owner.name + step.value; });""", "owner1", "owner1"),
    # More captured variables than a direct eval can number in 16 bits.
    "eval-closure-limit": ("""
        const names = count => Array.from({ length: count }, (_, i) => 'v' + i).join();
        try {
            const outer = Function(names(33000), 'return (' + names(33000).replaceAll('v', 'w')
                + ") => { return eval('[w1, w9000, w20000, w32999, v1, v9000, v20000, v32999].length'); }")();
            result = String(outer(1, 2));
        } catch (error) { result = error instanceof SyntaxError ? 'SyntaxError' : String(error); }""",
                           "SyntaxError", REFUSED),
    # A direct eval in a parameter list that names no parameter.
    "eval-argument-scope": ("""
        try {
            const take = ([] = eval('[1, 2]')) => 5;
            function keep({} = eval('({ a: arguments.length })')) { return arguments.length; }
            result = [take(), take([]), keep(), keep({}, 1)].join();
        } catch (error) { result = String(error); }""", "5,5,0,2", REFUSED),
    "indirect-code": ("""
        const kinds = [function () {}, function* () {}, async function () {}, async function* () {}];
        result = [...kinds.map(kind => () => kind.constructor('return 1')), () => (0, eval)('1'),
                  () => Reflect.construct(Function, ['return 1'])]
            // Without its own constructor a function inherits Object, which
            // only wraps the string. Nothing compiled in that case.
            .map(run => {
                try { const made = run(); return typeof made === 'function' || made === 1 ? 'ran' : 'inert'; }
                catch (error) { return String(error); }
            })
            .filter((text, i, all) => all.indexOf(text) === i).join();""", "ran", REFUSED),
    # A long slice used as a property name must own its characters.
    "atom-slice": ("""
        let sum = 0;
        for (const fill of ['0', 'ж']) {
            const text = fill.repeat(1800) + '7' + fill.repeat(1800);
            const part = text.substring(300, 1801), table = { [part]: 1 };
            const key = Object.keys(table)[0], mark = Symbol(part).description;
            sum += key.length + mark.length + table[text.substring(300, 1801)];
            if (key !== part || mark !== part) sum = NaN;
            if (fill === '0') sum += Number(key) + parseInt(mark, 10);
        }
        result = sum;""", "6020", "6020"),
    # The next three later fixes are absent from the published crate.
    "stack-limit-leak": ("""
        for (let i = 0; i < 200; i++) Error.stackTraceLimit = { i };
        Error.stackTraceLimit = 10;
        result = 'kept nothing';""", None, "kept nothing"),
    "stack-hook-leak": ("""
        Error.prepareStackTrace = { not: 'callable' };
        for (let i = 0; i < 200; i++) new Error(i);
        Error.prepareStackTrace = undefined;
        result = 'kept nothing';""", None, "kept nothing"),
    "async-generator-reentry": ("""
        const order = [];
        let release, calls = 0;
        const gate = new Promise(open => { release = open; });
        async function* steps() { yield 'a'; order.push('wait'); await gate; order.push('after'); yield 'b'; }
        const walk = steps();
        Object.defineProperty(Object.prototype, 'then', { configurable: true, get() {
            if (this !== globalThis && Object.hasOwn(this, 'done') && calls++ === 0) walk.next();
        } });
        walk.next().then(() => {
            delete Object.prototype.then;
            order.push('release');
            release();
        });
        Promise.resolve().then(() => {}).then(() => { result = ''; });
        (async () => { for (let i = 0; i < 40; i++) await null; result = order.join(); })();""",
                                "wait,after,release", "wait,release,after"),
}
