use super::Page;
use crate::runtime::Failure;
use engine::html::EditError;
use std::rc::Rc;

const SOURCE: &str = include_str!("../../fixtures/mdn/useful-eventtarget.html");
const HEIGHT: usize = 1616;
type Pixel = [u8; 4];
const WHITE: Pixel = [255; 4];
const BLUE: Pixel = [0, 127, 191, 255];
const PINK: Pixel = [191, 0, 127, 255];
const GREEN: Pixel = [127, 191, 0, 255];

fn idle(page: &mut Page) -> Result<(), Failure> {
    if page.vm.tick()? || page.paint_at_height(HEIGHT)?.is_some() {
        return Err(Failure::Mismatch);
    }
    let dom = page.dom.borrow();
    if dom.offline.reads != 0 || !dom.offline.submissions.is_empty() {
        return Err(Failure::Mismatch);
    }
    Ok(())
}

fn expect_tiles(page: &mut Page, first: Pixel, last: Pixel) -> Result<(), Failure> {
    let frame = page.paint_at_height(HEIGHT)?.ok_or(Failure::Mismatch)?;
    // Floats are deferred. In normal block flow 25% of the 304 px content
    // width is 76 px. Check even the margins and all fourteen untouched tiles.
    let mut expected = vec![255; 320 * HEIGHT * 4];
    for (top, color) in [(8, first), (1508, last)] {
        for y in top..top + 100 {
            for x in 8..84 {
                let start = (320 * y + x) * 4;
                expected[start..start + 4].copy_from_slice(&color);
            }
        }
    }
    if !frame.text.is_empty() || frame.pixels != expected {
        return Err(Failure::Mismatch);
    }
    idle(page)
}

fn open() -> Result<Page, Failure> {
    let mut page = Page::open(SOURCE)?;
    page.vm.eval(include_str!("delegation.js"))?;
    expect_tiles(&mut page, WHITE, WHITE)?;
    Ok(page)
}

pub fn check() -> Result<(), Failure> {
    let mut page = open()?;
    // Reuse the same event after each stop. Neither capture nor target
    // stops may leak into the next dispatch or cancel the default action.
    page.vm.eval(
        r#"
        dispatch(first, click, "capture", "CD", 0);
        dispatch(first, click, "target", "CDTS", 0);
        dispatch(first, new Event("click"), "normal", "CDTS", 0);
    "#,
    )?;
    idle(&mut page)?;
    page.vm
        .eval(r#"dispatch(first, click, "normal", "CDTSBO", 3)"#)?;
    expect_tiles(&mut page, BLUE, WHITE)?;
    page.vm.eval(
        r#"
        for (const value of ["rgb(0,0)", "rgb(256,0,0)", "rgb(0,0,0);color:red",
                             "rgb(1,2,3,4)", "rgb(0,1,-1)"]) rejectColor(first, value);
    "#,
    )?;
    idle(&mut page)?;
    page.vm
        .eval(r#"dispatch(last, click, "bubble", "CDTSB", 6)"#)?;
    expect_tiles(&mut page, BLUE, PINK)?;
    page.vm
        .eval(r#"dispatch(first, click, "prevent", "CDTSBO", 9)"#)?;
    expect_tiles(&mut page, GREEN, PINK)?;

    let owner = Rc::downgrade(&page.dom);
    let old = {
        let dom = page.dom.borrow();
        dom.walk(dom.document.root())
            .find(|id| dom.attr(*id, "class") == Some("tile"))
            .ok_or(Failure::Mismatch)?
    };
    drop(page);
    if owner.upgrade().is_some() {
        return Err(Failure::Mismatch);
    }
    let mut fresh = open()?;
    let stale = fresh
        .dom
        .borrow_mut()
        .document
        .set_attribute(old, "style", "background:red");
    if stale != Err(EditError::Stale) {
        return Err(Failure::Mismatch);
    }
    idle(&mut fresh)?;
    fresh
        .vm
        .eval(r#"dispatch(last, click, "normal", "CDTSBO", 3)"#)?;
    expect_tiles(&mut fresh, WHITE, BLUE)
}
