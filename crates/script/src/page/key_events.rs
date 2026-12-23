use super::Page;
use crate::runtime::Failure;
use std::rc::Rc;

// Only the trace is rendered. A valid local form action makes an unintended
// submission observable even though the control has no visual role here.
const SOURCE: &str = r#"<p id="out">Ready</p>
<form style="display:none" action="/submit"><input id="field" name="q" value="s"></form>"#;

fn expect(page: &mut Page, trace: &str) -> Result<(), Failure> {
    let frame = page.paint()?.ok_or(Failure::Mismatch)?;
    if frame.text != [trace] || page.paint()?.is_some() {
        return Err(Failure::Mismatch);
    }
    let dom = page.dom.borrow();
    if dom.offline.reads != 0 || !dom.offline.submissions.is_empty() {
        return Err(Failure::Mismatch);
    }
    Ok(())
}

fn turn(page: &mut Page, trace: &str) -> Result<(), Failure> {
    // Observe each timer after its jobs. A single final frame would miss
    // callbacks combined into one task or a delayed job checkpoint.
    if !page.vm.tick()? {
        return Err(Failure::Mismatch);
    }
    expect(page, trace)
}

fn start() -> Result<Page, Failure> {
    let mut page = Page::open(SOURCE)?;
    page.vm.eval(include_str!("key_events.js"))?;
    expect(&mut page, "Ready")?;
    if page.vm.tick()? {
        return Err(Failure::Mismatch);
    }
    page.vm.eval("blocked()")?;
    expect(&mut page, "KUKBUB")?;
    if page.vm.tick()? {
        return Err(Failure::Mismatch);
    }
    page.vm.eval("start()")?;
    expect(&mut page, "KBIUmqp")?;
    turn(&mut page, "KBIUmqpZ")?;
    turn(&mut page, "KBIUmqpZTab")?;
    Ok(page)
}

pub fn check() -> Result<(), Failure> {
    let pending = start()?;
    let owner = Rc::downgrade(&pending.dom);
    // Retire the VM after its callback and job have each queued nested
    // work. A page reusing the field ID must start with its own value.
    drop(pending);
    if owner.upgrade().is_some() {
        return Err(Failure::Mismatch);
    }

    let mut page = start()?;
    let mut trace = String::from("KBIUmqpZTab");
    for marker in ['P', 'N', 'L', 'D', 'E'] {
        trace.push(marker);
        turn(&mut page, &trace)?;
    }
    page.vm.eval("check(field.value === 'sA')")?;
    if page.vm.tick()? || page.paint()?.is_some() {
        return Err(Failure::Mismatch);
    }
    Ok(())
}
