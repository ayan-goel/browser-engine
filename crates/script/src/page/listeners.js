const item = document.getElementById("item");
const outer = item.parentElement;
const check = ok => { if (!ok) throw Error("DOM action mismatch"); };
const click = new Event("click", { bubbles: true, cancelable: true });

function fire(node, event, allowed = true) {
    check(node.dispatchEvent(event) === allowed);
    check(event.target === node && event.currentTarget === null && event.eventPhase === 0);
    check(event.defaultPrevented === !allowed);
}

function identity() {
    let trace = "";
    function log(event) {
        check(this === event.currentTarget && event.target === item);
        trace += event.eventPhase;
    }
    outer.addEventListener("click", log, true);
    outer.addEventListener("click", log, { capture: true, once: true });
    outer.addEventListener("click", log);
    item.addEventListener("click", log, { once: true });
    item.addEventListener("click", log);
    outer.removeEventListener("CLICK", log);
    outer.removeEventListener("click", () => {});
    fire(item, click);
    fire(item, click);
    check(trace === "12313");
    outer.removeEventListener("click", log, { capture: true });
    fire(item, click);
    check(trace === "123133");
    outer.removeEventListener("click", log, false);
    fire(item, click);
    check(trace === "123133");
}

function duringDispatch() {
    let trace = "";
    const late = () => { trace += "L"; };
    const bubble = () => { trace += "B"; };
    item.addEventListener("edit", () => {
        trace += "A";
        item.removeEventListener("edit", late);
        item.addEventListener("edit", late);
        outer.removeEventListener("edit", bubble);
    }, { once: true });
    item.addEventListener("edit", late);
    item.addEventListener("edit", () => { trace += "S"; });
    outer.addEventListener("edit", bubble);
    const edit = new Event("edit", { bubbles: true });
    fire(item, edit);
    check(trace === "AS");
    fire(item, edit);
    check(trace === "ASSL");
}

function nested() {
    let trace = "";
    const event = new Event("nested", { bubbles: true });
    outer.addEventListener("nested", e => {
        trace += "C";
        let rejected = false;
        try { outer.dispatchEvent(e); }
        catch (error) { rejected = error.name === "InvalidStateError"; }
        check(rejected);
        fire(item, new Event("nested", { bubbles: true }));
        check(e.currentTarget === outer && e.eventPhase === 1 && e.target === item);
        e.stopImmediatePropagation();
    }, { once: true, capture: true });
    outer.addEventListener("nested", () => { trace += "D"; }, true);
    item.addEventListener("nested", () => { trace += "T"; });
    outer.addEventListener("nested", () => { trace += "B"; });
    fire(item, event);
    check(trace === "CDTB");
    fire(item, event);
    check(trace === "CDTBDTB");
}

function afterThrow() {
    const failure = Error("listener");
    const event = new Event("throw", { cancelable: true });
    let runs = 0;
    item.addEventListener("throw", e => {
        e.preventDefault();
        e.stopImmediatePropagation();
        throw failure;
    }, { once: true });
    item.addEventListener("throw", () => { runs++; });
    let caught = false;
    try { item.dispatchEvent(event); }
    catch (error) { caught = error === failure; }
    check(caught && event.currentTarget === null && event.eventPhase === 0 && runs === 0);
    fire(item, event, false);
    check(runs === 1);
}

identity();
duringDispatch();
nested();
afterThrow();
