"use strict";
function check(condition) {
    if (!condition) throw Error("unexpected DOM result");
}

function rejects(action, name) {
    try { action(); }
    catch (error) {
        check(error.name === name);
        return;
    }
    throw Error("missing rejection");
}

check(typeof Proxy === "undefined" && !("Proxy" in globalThis));
const main = document.querySelector("MAIN");
const outside = document.querySelector(".row");
const first = main.querySelector(".row");
const last = main.lastElementChild;
const group = first.parentElement;
const rows = main.querySelectorAll(".row");
const all = document.querySelectorAll(".row");
check(main !== null && main.querySelector("main") === null);
check(main.querySelector("#outside") === null && main.querySelectorAll("#outside").length === 0);
check(document.querySelector("html") === main.parentElement.parentElement);
check(first === document.getElementById("i-1") && first === main.querySelector("#i-1"));
check(first === main.querySelector(" [DATA-READ-STATE] "));
check(first === main.querySelector("[data-read-state='New']"));
check(main.querySelector("[data-read-state=new]") === null);
check(main.querySelector("[data-read-state=new i]") === first);
check(main.querySelector(".Row") === null && main.querySelector(".ro") === null);
check(all.length === 3 && all[0] === outside && all[1] === first && all[2] === last);
check(rows.length === 2 && rows[0] === first && rows.item(1) === last);
check(rows.item(2) === null && rows[2] === undefined && [...rows][1] === last);
check(rows !== main.querySelectorAll(".row"));
const seen = [];
rows.forEach((node, i, list) => {
    check(list === rows && i === seen.length);
    seen.push(node);
});
check(seen.length === 2 && seen[0] === first && seen[1] === last);
rejects(() => { rows[0] = last; }, "TypeError");
for (const root of [document, main]) {
    for (const method of ["querySelector", "querySelectorAll"]) {
        rejects(() => root[method](), "TypeError");
        rejects(() => root[method].call({}, ".row"), "TypeError");
        for (const bad of ["", "#", ".", ".row*", "div,p", "p.row", "[id]x", "[", "[id=]",
                           "main div", "[id][class]", ".row/*", "x".repeat(515)]) {
            rejects(() => root[method](bad), "SyntaxError");
        }
    }
}

check(first.matches("DIV") && first.matches(".row") && !first.matches("#outside"));
check(first.closest(".row") === first && first.closest("section") === group);
check(first.closest("MAIN") === main && first.closest(".missing") === null);
check(first.closest("[DATA-READ-STATE=new i]") === first && !first.matches("[data-read-state=new]"));
for (const method of ["matches", "closest"]) {
    rejects(() => first[method](), "TypeError");
    rejects(() => first[method].call({}, ".row"), "TypeError");
    check(first[method](" ".repeat(510) + ".row"));
    for (const bad of ["", "div,p", ".new.row", "main div", ".row/*", " ".repeat(511) + ".row"]) {
        rejects(() => first[method](bad), "SyntaxError");
    }
}

const data = first.dataset;
check(data === first.dataset && data.readState === "New" && data.unknown === undefined);
check("readState" in data && Object.keys(data).includes("readState"));
check(delete data.absent);
rejects(() => { data["read-state"] = "bad"; }, "SyntaxError");
rejects(() => { data["bad key"] = 1; }, "InvalidCharacterError");
rejects(() => Object.defineProperty(data, "shadow", {value: "bad"}), "TypeError");
check(data.readState === "New" && data.shadow === undefined);
rejects(() => document.createElement("bad name"), "InvalidCharacterError");
rejects(() => group.append(last, "text"), "TypeError");
rejects(() => group.append(last, main), "HierarchyRequestError");
rejects(() => group.appendChild(group), "HierarchyRequestError");
rejects(() => group.appendChild({}), "TypeError");
rejects(() => group.appendChild(), "TypeError");
rejects(() => document.createElement(), "TypeError");
check(group.append() === undefined && last.parentElement === main && main.lastElementChild === last);

// The enclosing fixture requires the initial scene to stay clean.
// Forced presence must retain the original value without an edit.
check(first.toggleAttribute("DATA-READ-STATE", true) === true);
check(first.toggleAttribute("hidden", false) === false);
check(first.removeAttribute("missing") === undefined);
check(data.readState === "New");
for (const method of ["removeAttribute", "toggleAttribute"]) {
    rejects(() => first[method](), "TypeError");
    rejects(() => first[method].call({}, "id"), "TypeError");
}
rejects(() => first.toggleAttribute("bad name", false), "InvalidCharacterError");

check(document.isConnected && document.ownerDocument === null && document.contains(document));
check(first.ownerDocument === document && first.isConnected && document.contains(first));
check(main.contains(first) && first.contains(first) && !first.contains(main));
check(!group.contains(document) && !document.contains(null) && !first.contains(undefined));
rejects(() => first.contains(), "TypeError");
rejects(() => document.contains({}), "TypeError");
rejects(() => first.contains.call({}, null), "TypeError");
check(first.id === "i-1" && group.id === "" && first.hidden === false);
first.hidden = false;

function reflect() {
    first.id = "revised";
    check(document.getElementById("i-1") === null && main.querySelector("#revised") === first);
    first.id = "";
    check(document.getElementById("") === null && first.hasAttribute("id"));
    first.setAttribute("ID", "i-1");
    check(first.id === "i-1");
    first.hidden = true;
    check(first.hasAttribute("hidden") && first.hidden === true);
    first.hidden = false;
    check(!first.hasAttribute("hidden"));
    check(first.toggleAttribute("data-mark") && data.mark === "");
    check(!first.toggleAttribute("DATA-MARK") && !("mark" in data));
    check(first.toggleAttribute("data-mark", "false"));
    first.removeAttribute("DATA-MARK");
    check(!first.hasAttribute("data-mark"));
    first.setAttribute("DATA-READ-STATE", "Old");
    check(data.readState === "Old");
    data.itemId = 42;
    data.lv2Name = null;
    check(first.getAttribute("data-item-id") === "42" && data.lv2Name === "null");
    data.__proto__ = "literal";
    check(first.getAttribute("data-__proto__") === "literal" && Object.getPrototypeOf(data) === null);
    check(delete data.__proto__ && data.__proto__ === undefined);
    data.readState = "Done";
    check(main.querySelector("[data-read-state=Done]") === first);
    check(delete data.itemId && !first.hasAttribute("data-item-id"));
    check(!("itemId" in data) && !Object.keys(data).includes("itemId"));
}

function detach() {
    group.remove();
    group.remove();
    check(!group.isConnected && !first.isConnected && group.contains(first));
    check(first.ownerDocument === document && !main.contains(first) && !document.contains(first));
    check(group.parentElement === null && group.querySelector(".row") === first);
    check(first.closest("main") === null && first.closest("section") === group);
    check(first.matches("[data-read-state=Done]"));
    check(document.querySelector("#i-1") === null && main.querySelector(".row") === last);
    check(rows.length === 2 && rows[0] === first && data.readState === "Done");
    const added = document.createElement("DiV");
    added.className = "row";
    added.textContent = "C";
    check(group.appendChild(added) === added && group.querySelectorAll("div")[1] === added);
    check(group.append(added, first, added) === undefined);
    check(group.firstElementChild === first && group.lastElementChild === added);
    check(document.querySelectorAll(".row").length === 2);
}

function move() {
    check(main.appendChild(group) === group);
    const added = group.lastElementChild;
    main.append(added, first);
    check(first.isConnected && document.contains(first) && main.contains(first));
    check(!group.contains(first) && group.ownerDocument === document);
    check(group.firstElementChild === null && group.querySelectorAll(".row").length === 0);
    const current = main.querySelectorAll(".row");
    check(current.length === 3 && current[0] === last && current[1] === added && current[2] === first);
    check(rows.length === 2 && rows[0] === first && rows[1] === last && all.length === 3);
    check(document.getElementById("i-1") === first && first.parentElement === main);
    check(delete data.readState && first.dataset.readState === undefined);
    check(!main.querySelector("[data-read-state]"));
    setTimeout(() => { rows[0].dataset.readState = "late"; }, 1);
}
