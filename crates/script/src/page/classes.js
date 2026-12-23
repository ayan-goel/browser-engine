const classes = item.classList;
check(classes === document.querySelector("#item").classList);
check(!item.hasAttribute("CLASS") && item.className === "");
classes.remove("absent");
check(!classes.toggle("absent", false) && !item.hasAttribute("class"));

function rejects(edit, name) {
    const before = item.getAttribute("class");
    let rejected = false;
    try { edit(); }
    catch (error) { rejected = error.name === name; }
    check(rejected && item.getAttribute("class") === before);
}

function invalidEdits() {
    rejects(() => classes.add("good", ""), "SyntaxError");
    rejects(() => classes.remove("ready", ""), "SyntaxError");
    for (const space of [" ", "\t", "\n", "\r", "\f"]) {
        const bad = "two" + space + "words";
        rejects(() => classes.add("good", bad), "InvalidCharacterError");
        rejects(() => classes.remove("ready", bad), "InvalidCharacterError");
        rejects(() => classes.toggle(bad, false), "InvalidCharacterError");
        check(!classes.contains(bad));
    }
    rejects(() => classes.toggle(""), "SyntaxError");
    check(!classes.contains(""));
    classes.add("ready");
    classes.remove("absent");
    check(classes.toggle("ready", true));
}

function reflect() {
    item.className = "  one\tONE\none\rtwo\fthree  ";
    check(item.hasAttribute("ClAsS") && item.getAttribute("class") === item.className);
    check(classes.contains("one") && classes.contains("ONE") && !classes.contains("One"));
    classes.add("three", "four", "four");
    check(item.className === "one ONE two three four");
    classes.remove("one", "two", "one", "three", "four");
    check(item.className === "ONE");
    item.setAttribute("CLASS", "x\u00a0y");
    check(classes.contains("x\u00a0y") && !classes.contains("x"));
    check(!classes.toggle("x\u00a0y"));
    check(item.className === "" && item.hasAttribute("class"));
    check(classes.toggle("ready") && classes.contains("ready"));
    check(classes.toggle("ready", true) && !classes.toggle("other", false));
    check(!classes.toggle("ready", false));
    const token = { toString() { item.className = "ready"; return "ready"; } };
    check(classes.contains(token));
}

function arm() {
    item.addEventListener("click", e => {
        e.stopImmediatePropagation();
        classes.add("active");
        setTimeout(() => {
            classes.remove("active");
            queueMicrotask(() => classes.toggle("done", true));
        }, 1);
    }, { once: true });
    let repeats = 0;
    item.addEventListener("click", () => { repeats++; });
    fire(item, click);
    check(repeats === 0 && item.className === "ready active");
    fire(item, click);
    check(repeats === 1);
}
