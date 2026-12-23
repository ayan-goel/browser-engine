use super::{Frame, Page, render};
use crate::runtime::Failure;
use engine::html::{self, EditError};
use engine::paint::Painter;
use std::rc::Rc;

const SOURCE: &str = include_str!("../../fixtures/mdn/index.html");
// Include the whole message below the form without changing the viewport
// of the original cases. Use the same scale and pinned fonts in both paints.
const HEIGHT: usize = 200;
// Visible fields retain the preceding collapsed space in each label.
// The upstream script edits a separate value map, leaving markup intact.
const FORM: &[u8] = br#"<style>div { margin-bottom: 10px }</style>
<body><form>
<div><label>First name: </label><input type=text></div>
<div><label>Last name: </label><input type=text></div>
<div><input type=submit></div>
</form>"#;

fn reference(paragraph: &[u8]) -> Result<Frame, Failure> {
    let doc = html::parse([FORM, paragraph], None).map_err(|_| Failure::Script)?;
    let mut painter = Painter::new().map_err(|_| Failure::Script)?;
    render(&mut painter, &doc, HEIGHT)
}

fn expect_frame(page: &mut Page, expected: &Frame) -> Result<(), Failure> {
    let frame = page.paint_at_height(HEIGHT)?.ok_or(Failure::Mismatch)?;
    let dom = page.dom.borrow();
    if frame != *expected || dom.offline.reads != 0 || !dom.offline.submissions.is_empty() {
        return Err(Failure::Mismatch);
    }
    drop(dom);
    if page.vm.tick()? || page.paint_at_height(HEIGHT)?.is_some() {
        return Err(Failure::Mismatch);
    }
    Ok(())
}

fn check_lookup(page: &Page) -> Result<(), Failure> {
    page.vm.eval(
        r#"
        if (document.querySelector("INPUT") !== document.getElementById("fname")
            || document.querySelector("article") !== null) throw Error();
        for (const selector of ["", "form p", "input#fname", "p,div", "π"]) {
            let rejected = false;
            try { document.querySelector(selector); }
            catch (e) { rejected = e instanceof SyntaxError; }
            if (!rejected) throw Error();
        }
    "#,
    )
}

pub fn check() -> Result<(), Failure> {
    let initial = reference(b"<p></p>")?;
    let warning = reference(b"<p>You need to fill in both names!</p>")?;
    if initial.text != ["First name: ", "Last name: ", "Submit"]
        || warning.text
            != [
                "First name: ",
                "Last name: ",
                "Submit",
                "You need to fill in both names!",
            ]
        || initial.pixels == warning.pixels
        || warning.pixels.len() != 320 * HEIGHT * 4
    {
        return Err(Failure::Mismatch);
    }

    let mut page = Page::open(SOURCE)?;
    expect_frame(&mut page, &initial)?;
    check_lookup(&page)?;
    // Dispatch only the event for the valid control. Never ask the host
    // to submit a completed form or infer a destination for an absent action.
    page.vm.eval(
        r#"
        document.getElementById("fname").value = "A";
        document.getElementById("lname").value = "B";
        const submit = () => {
            const event = new Event("submit", {bubbles:true, cancelable:true});
            const allowed = document.querySelector("form").dispatchEvent(event);
            if (allowed === event.defaultPrevented) throw Error();
            return allowed;
        };
        if (!submit()) throw Error();
    "#,
    )?;
    if page.paint_at_height(HEIGHT)?.is_some() {
        return Err(Failure::Mismatch);
    }
    page.vm.eval(
        r#"
        document.getElementById("lname").value = "";
        if (submit()) throw Error();
    "#,
    )?;
    expect_frame(&mut page, &warning)?;

    // Keep just the old handle. Reopening identical bytes reuses the same
    // tree positions, so an index-only check could dirty the new paragraph.
    let retired = Rc::downgrade(&page.dom);
    let paragraph = {
        let dom = page.dom.borrow();
        dom.walk(dom.document.root())
            .find(|id| dom.tag(*id) == Some("p"))
            .ok_or(Failure::Script)?
    };
    drop(page);
    if retired.upgrade().is_some() {
        return Err(Failure::Mismatch);
    }
    let mut current = Page::open(SOURCE)?;
    expect_frame(&mut current, &initial)?;
    let stale = current
        .dom
        .borrow_mut()
        .document
        .set_text_content(paragraph, "late");
    if stale != Err(EditError::Stale) || current.paint_at_height(HEIGHT)?.is_some() {
        return Err(Failure::Mismatch);
    }
    current.vm.eval(
        r#"
        document.getElementById("lname").value = "B";
        document.querySelector("form").requestSubmit();
    "#,
    )?;
    expect_frame(&mut current, &warning)
}
