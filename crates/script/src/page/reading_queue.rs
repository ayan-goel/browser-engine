//! A closed, synthetic book queue. No fixture text crosses the worker boundary.
use super::{Page, render};
use crate::runtime::Failure;
use engine::{html, paint::Painter};
use std::rc::Rc;

const QUEUE: &str = r#"<style>
body{margin:0}
#book{--gap:2px;--edge:1px;--span:80px;--paper:white;
    width:var(--span);padding-inline:var(--gap);border:solid black;
    border-width:var(--edge);background:var(--paper);line-height:20px}
#book.busy{--gap:5px;--span:100px;--paper:yellow}
#book.done{--edge:2px;--gap:8px;--span:120px;--paper:lime}
</style><main id="book">Ready</main><script>
const book = document.getElementById("book");
let turns = 0;
function unexpected() { throw Error("retired listener"); }
book.addEventListener("click", event => {
    event.preventDefault();
    book.removeEventListener("click", unexpected);
    book.classList.add("busy");
    book.textContent = "Queued";
    const timer = setInterval((element, label) => {
        if (element !== book || !book.classList.contains("busy")) throw Error();
        ++turns;
        if (turns === 1) {
            queueMicrotask(() => { element.textContent = label; });
        } else {
            clearInterval(timer);
            element.classList.remove("busy");
            element.classList.add("done");
            Promise.resolve().then(() => { element.textContent = "Done"; });
        }
    }, 4, book, "Reading");
}, {once:true});
book.addEventListener("click", unexpected);
function click() {
    return book.dispatchEvent(new Event("click", {cancelable:true, bubbles:true}));
}
</script>"#;

fn expect(
    page: &mut Page,
    title: &str,
    width: u8,
    gap: u8,
    edge: u8,
    paper: &str,
) -> Result<(), Failure> {
    // Longhands and literal values isolate the reference from variable
    // expansion, listener state, logical edge mapping and earlier frames.
    let source = format!(
        "<body style='margin:0'><main style='width:{width}px;padding:0 {gap}px;\
        border:{edge}px solid black;background:{paper};line-height:20px'>{title}</main>"
    );
    let doc = html::parse([source.as_bytes()], None).map_err(|_| Failure::Script)?;
    let mut painter = Painter::new().map_err(|_| Failure::Script)?;
    let actual = page.paint()?.ok_or(Failure::Mismatch)?;
    if actual.text != [title]
        || actual != render(&mut painter, &doc, 100)?
        || page.paint()?.is_some()
    {
        return Err(Failure::Mismatch);
    }
    Ok(())
}

pub fn check() -> Result<(), Failure> {
    let mut page = Page::open(QUEUE)?;
    expect(&mut page, "Ready", 80, 2, 1, "white")?;
    page.vm.eval("if (click() || !click()) throw Error()")?;
    expect(&mut page, "Queued", 100, 5, 1, "yellow")?;
    for (label, width, gap, edge, paper) in [
        ("Reading", 100, 5, 1, "yellow"),
        ("Done", 120, 8, 2, "lime"),
    ] {
        if !page.vm.tick()? {
            return Err(Failure::Mismatch);
        }
        expect(&mut page, label, width, gap, edge, paper)?;
    }
    page.vm.eval("if (turns !== 2 || !click()) throw Error()")?;
    if page.vm.tick()? || page.paint()?.is_some() {
        return Err(Failure::Mismatch);
    }

    // Discard a second copy while its first timer is pending. A new VM
    // with the same fixture IDs must see neither old wrappers nor tasks.
    let pending = Page::open(QUEUE)?;
    pending.vm.eval("click()")?;
    let held = Rc::downgrade(&pending.dom);
    drop(pending);
    let mut fresh = Page::open(QUEUE)?;
    if held.upgrade().is_some() || fresh.vm.tick()? {
        return Err(Failure::Mismatch);
    }
    expect(&mut fresh, "Ready", 80, 2, 1, "white")
}
