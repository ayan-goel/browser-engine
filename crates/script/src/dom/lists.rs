use crate::page::{Frame, Page};
use crate::runtime::Failure;
use engine::html::{EditError, NodeId};
use std::rc::Rc;

const SOURCE: &str = r#"<!doctype html><style>[data-read-state=Done]{background:blue}</style>
<body style="margin:0"><div id="outside" class="row">X</div><main><section>
<div id="i-1" class="new row" data-read-state="New">A</div></section><div class="row">B</div></main>"#;

fn frame(page: &mut Page, expected: &'static str) -> Result<Frame, Failure> {
    let actual = page.paint()?.ok_or(Failure::Mismatch)?;
    // Compare every run and pixel with a literal page that never queries
    // or moves nodes. A second frame would indicate a spurious dirty edit.
    if actual != Page::open(expected)?.paint()?.ok_or(Failure::Mismatch)? || page.paint()?.is_some()
    {
        return Err(Failure::Mismatch);
    }
    let dom = page.dom.borrow();
    if dom.offline.reads != 0 || !dom.offline.submissions.is_empty() {
        return Err(Failure::Mismatch);
    }
    Ok(actual)
}

fn open() -> Result<(Page, NodeId, Frame), Failure> {
    let mut page = Page::open(SOURCE)?;
    let initial = frame(
        &mut page,
        "<body style='margin:0'><div>X</div><div>A</div><div>B</div>",
    )?;
    page.vm.eval(include_str!("lists.js"))?;
    if page.vm.tick()? || page.paint()?.is_some() || initial.text != ["X", "A", "B"] {
        return Err(Failure::Mismatch);
    }
    let id = {
        let dom = page.dom.borrow();
        dom.walk(dom.document.root())
            .find(|id| dom.attr(*id, "id") == Some("i-1"))
            .ok_or(Failure::Mismatch)?
    };
    Ok((page, id, initial))
}

fn budget(page: &mut Page, id: NodeId) -> Result<(), Failure> {
    // Reserve exactly the six name bytes of data-x and two UTF-8 bytes
    // for é. A refused write and a deletion must leave the ledger intact.
    page.dom
        .borrow_mut()
        .document
        .set_attribute(id, "pad", &"x".repeat((1 << 20) - 3 - 8))
        .map_err(|_| Failure::Mismatch)?;
    if page.paint()?.is_none() {
        return Err(Failure::Mismatch);
    }
    page.vm.eval(
        r#"
        rejects(() => { data.x = "é!"; }, "TypeError");
        check(data.x === undefined);
    "#,
    )?;
    if page.paint()?.is_some() {
        return Err(Failure::Mismatch);
    }
    page.vm.eval(
        r#"
        data.x = "é";
        check(first.getAttribute("data-x") === "é");
        check(first.toggleAttribute("data-x", true) && data.x === "é");
        check(delete data.x && data.x === undefined);
        check(!first.toggleAttribute("data-x", false));
        rejects(() => first.toggleAttribute("data-x"), "TypeError");
        rejects(() => { first.id = "other"; }, "TypeError");
        rejects(() => { first.hidden = true; }, "TypeError");
        check(first.id === "i-1" && first.hidden === false);
        rejects(() => { data.x = ""; }, "TypeError");
    "#,
    )?;
    if page.paint()?.is_none() || page.paint()?.is_some() {
        return Err(Failure::Mismatch);
    }
    Ok(())
}

pub fn check() -> Result<(), Failure> {
    let (mut page, old, initial) = open()?;
    page.vm.eval("reflect()")?;
    let blue = frame(
        &mut page,
        "<body style='margin:0'><div>X</div><div style='background:blue'>A</div><div>B</div>",
    )?;
    if blue.pixels == initial.pixels {
        return Err(Failure::Mismatch);
    }
    page.vm.eval("detach()")?;
    frame(&mut page, "<body style='margin:0'><div>X</div><div>B</div>")?;
    page.vm.eval("move()")?;
    frame(
        &mut page,
        "<body style='margin:0'><div>X</div><div>B</div><div>C</div><div>A</div>",
    )?;

    // A pending timer retains the snapshot. The old VM must release the
    // document before identical markup reuses the same arena positions.
    let owner = Rc::downgrade(&page.dom);
    drop(page);
    if owner.upgrade().is_some() {
        return Err(Failure::Mismatch);
    }
    let (mut fresh, current, reopened) = open()?;
    {
        let mut dom = fresh.dom.borrow_mut();
        if dom.document.remove_attribute(old, "data-read-state") != Err(EditError::Stale)
            || dom.document.append_child(current, old) != Err(EditError::Stale)
            || dom.document.remove(old) != Err(EditError::Stale)
            || dom.attr(current, "data-read-state") != Some("New")
        {
            return Err(Failure::Mismatch);
        }
    }
    if fresh.paint()?.is_some() || initial != reopened {
        return Err(Failure::Mismatch);
    }
    budget(&mut fresh, current)
}
