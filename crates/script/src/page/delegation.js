const first = container.firstElementChild;
const last = container.lastElementChild;
if (first === last || first.parentElement !== container || last.parentElement !== container
    || first.firstElementChild !== null || last.lastElementChild !== null
    || container !== document.getElementById("container")
    || document.querySelector("#Container") !== null) throw Error();

for (const selector of ["#", "#container div", "#container.tile", "#π"]) {
    let rejected = false;
    try { document.querySelector(selector); }
    catch (e) { rejected = e instanceof SyntaxError; }
    if (!rejected) throw Error();
}

function rejectColor(tile, color) {
    const before = tile.getAttribute("style");
    let rejected = false;
    try { tile.style.backgroundColor = color; }
    catch (e) { rejected = e instanceof TypeError; }
    if (!rejected || tile.getAttribute("style") !== before) throw Error();
}

// Exercise unrelated inline declarations on a detached control so the
// page's sixteen tiles stay untouched until a delegated click.
const control = document.createElement("div");
control.setAttribute("style", "background-color:rgb(0,0,0);color:red");
rejectColor(control, "rgb(1,2,3)");

// Supply fixed fractions only in this test VM. Counting consumed samples
// detects a stray delegated call even if it paints the same color.
const samples = [0, .5, .75, .75, 0, .5, .5, .75, 0];
let consumed = 0;
Math.random = () => samples[consumed++];

let trace, mode, target;
function record(event, node, phase, letter) {
    if (event.target !== target || event.currentTarget !== node
        || event.eventPhase !== phase) throw Error();
    trace += letter;
}
container.addEventListener("click", event => {
    record(event, container, 1, "C");
    if (mode === "capture") event.stopPropagation();
}, true);
container.addEventListener("click", event => record(event, container, 1, "D"), true);
for (const tile of [first, last]) {
    tile.addEventListener("click", event => {
        record(event, tile, 2, "T");
        if (mode === "target") event.stopPropagation();
        if (mode === "prevent") event.preventDefault();
    });
    tile.addEventListener("click", event => record(event, tile, 2, "S"));
}
container.addEventListener("click", event => {
    // The page installed its listener first, so its edit must be visible here.
    const colors = ["rgb(0, 127, 191)", "rgb(191, 0, 127)", "rgb(127, 191, 0)"];
    if (target.getAttribute("style") !== "background-color:" + colors[consumed / 3 - 1]
        || container.getAttribute("style") !== null) throw Error();
    record(event, container, 3, "B");
    if (mode === "bubble") event.stopPropagation();
});
const body = document.querySelector("body");
body.addEventListener("click", event => record(event, body, 3, "O"));

const click = new Event("click", {bubbles: true, cancelable: true});
function dispatch(tile, event, action, order, count) {
    trace = "";
    target = tile;
    mode = action;
    const allowed = tile.dispatchEvent(event);
    if (trace !== order || consumed !== count || event.eventPhase !== 0
        || event.currentTarget !== null || event.target !== tile
        || event.defaultPrevented !== (action === "prevent")
        || allowed === event.defaultPrevented) throw Error();
}
