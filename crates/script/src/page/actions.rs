use super::{Page, render};
use crate::runtime::Failure;
use engine::html::{self, EditError, NodeId};
use engine::paint::Painter;
use std::rc::Rc;

const SOURCE: &str = r#"<style>
    .ready { background-color: red }
    .ready.active { background-color: blue }
    .ready.done { background-color: green }
</style><body style="margin:0"><main><div id="item">Item</div></main>"#;

fn item(page: &Page) -> Result<NodeId, Failure> {
    let dom = page.dom.borrow();
    dom.walk(dom.document.root())
        .find(|id| dom.attr(*id, "id") == Some("item"))
        .ok_or(Failure::Mismatch)
}

fn expect_frame(page: &mut Page, color: &str, pixel: [u8; 4]) -> Result<(), Failure> {
    // Keep the text fixed so only the class selectors can explain a changed
    // frame. The script-free reference uses a direct declaration instead.
    let reference = format!(
        "<body style='margin:0'><main><div style='background-color:{color}'>Item</div></main>"
    );
    let doc = html::parse([reference.as_bytes()], None).map_err(|_| Failure::Script)?;
    let mut painter = Painter::new().map_err(|_| Failure::Script)?;
    let expected = render(&mut painter, &doc, 100)?;
    let frame = page.paint()?.ok_or(Failure::Mismatch)?;
    // Check the top-right background independently of both render paths.
    if frame.text != ["Item"]
        || frame.pixels.len() != 320 * 100 * 4
        || frame.pixels[319 * 4..320 * 4] != pixel
        || frame != expected
        || page.paint()?.is_some()
    {
        return Err(Failure::Mismatch);
    }
    let dom = page.dom.borrow();
    if dom.offline.reads != 0 || !dom.offline.submissions.is_empty() {
        return Err(Failure::Mismatch);
    }
    Ok(())
}

fn open() -> Result<Page, Failure> {
    let mut page = Page::open(SOURCE)?;
    expect_frame(&mut page, "white", [255; 4])?;
    page.vm.eval(include_str!("listeners.js"))?;
    page.vm.eval(include_str!("classes.js"))?;
    if page.vm.tick()? || page.paint()?.is_some() {
        return Err(Failure::Mismatch);
    }
    page.vm.eval("reflect()")?;
    expect_frame(&mut page, "red", [255, 0, 0, 255])?;
    page.vm.eval("invalidEdits()")?;
    if page.paint()?.is_some() {
        return Err(Failure::Mismatch);
    }
    Ok(page)
}

fn budget() -> Result<(), Failure> {
    // The existing ledger charges five name bytes and two UTF-8 bytes for
    // é. Precharge in Rust so a large string never runs through a JS task.
    for remaining in [8, 7, 6] {
        let mut page = Page::open(SOURCE)?;
        let id = item(&page)?;
        page.dom
            .borrow_mut()
            .document
            .set_attribute(id, "data", &"a".repeat((1 << 20) - 4 - remaining))
            .map_err(|_| Failure::Mismatch)?;
        expect_frame(&mut page, "white", [255; 4])?;
        page.vm
            .eval("const item = document.getElementById('item')")?;
        if remaining >= 7 {
            page.vm.eval("item.classList.add('é')")?;
            if page.dom.borrow().attr(id, "class") != Some("é") || page.paint()?.is_none() {
                return Err(Failure::Mismatch);
            }
            page.vm.eval(
                r#"
                const list = item.classList;
                for (const edit of [() => list.replace("é", "x"), () => list.value = "x"]) {
                    let rejected = false;
                    try { edit(); } catch (error) { rejected = error instanceof TypeError; }
                    if (!rejected || list.value !== "é" || list.item(0) !== "é") throw Error();
                }
            "#,
            )?;
            if page.paint()?.is_some() {
                return Err(Failure::Mismatch);
            }
        } else {
            page.vm.eval(
                r#"
                for (const edit of [() => item.classList.add("é"), () => item.className = "é"]) {
                    let rejected = false;
                    try { edit(); } catch (error) { rejected = error instanceof TypeError; }
                    if (!rejected || item.hasAttribute("class")) throw Error();
                }
                "#,
            )?;
            if page.paint()?.is_some() {
                return Err(Failure::Mismatch);
            }
            page.vm.eval("item.classList.add('x')")?;
            if page.dom.borrow().attr(id, "class") != Some("x") {
                return Err(Failure::Mismatch);
            }
        }
    }
    Ok(())
}

pub fn check() -> Result<(), Failure> {
    let mut page = open()?;
    page.vm.eval("arm()")?;
    expect_frame(&mut page, "blue", [0, 0, 255, 255])?;
    let owner = Rc::downgrade(&page.dom);
    let old = item(&page)?;
    // Retire the first VM with a pending timer holding the live token list.
    // Reuse the same markup to catch an index mistaken for a document ID.
    drop(page);
    if owner.upgrade().is_some() {
        return Err(Failure::Mismatch);
    }
    let mut fresh = open()?;
    let stale = fresh
        .dom
        .borrow_mut()
        .document
        .set_attribute(old, "class", "done");
    if stale != Err(EditError::Stale) || fresh.paint()?.is_some() {
        return Err(Failure::Mismatch);
    }
    fresh.vm.eval("arm()")?;
    expect_frame(&mut fresh, "blue", [0, 0, 255, 255])?;
    if !fresh.vm.tick()? {
        return Err(Failure::Mismatch);
    }
    expect_frame(&mut fresh, "green", [0, 128, 0, 255])?;
    fresh.vm.eval("check(item.className === 'ready done')")?;
    if fresh.vm.tick()? || fresh.paint()?.is_some() {
        return Err(Failure::Mismatch);
    }
    budget()
}
