use crate::page::Page;
use crate::runtime::Failure;
use rquickjs::Function;
use std::io::{self, Write};

pub fn timer(interrupt: bool) -> Result<(), Failure> {
    let mut page = Page::open(
        r#"<p id="out">old</p>
        <form id="post" action="/submit" method="post"><input name="tag" value="old"></form>"#,
    )?;
    page.vm.task(|ctx| {
        // Only this compiled callback receives the signal function. It
        // accepts no data, and a failed write cannot count as navigation.
        let signal = Function::new(ctx.clone(), move || {
            if interrupt {
                let mut output = io::stdout().lock();
                output.write_all(b"T")?;
                output.flush()?;
            }
            Ok::<_, rquickjs::Error>(interrupt)
        })?;
        let arm: Function = ctx.eval(
            r#"signal => setTimeout(() => {
                const out = document.getElementById("out");
                out.textContent = "leaving";
                document.getElementById("post").requestSubmit();
                queueMicrotask(() => { out.textContent += "Job"; });
                setTimeout(() => { out.textContent += "Timer"; });
                if (signal()) { for (;;) {} }
            })"#,
        )?;
        arm.call::<_, ()>((signal,))
    })?;
    // The control runs the same queued mutations to completion. A worker
    // intended for cancellation must never return normally from this tick.
    assert!(page.vm.tick()?);
    assert!(!interrupt);
    assert_eq!(page.dom.borrow().offline.submissions.len(), 1);
    // The static field stays visible across both turns. Avoid dumping
    // control contents when the worker reports a mismatch.
    assert!(page.paint()?.unwrap().text == ["leavingJob", "old"]);
    assert!(page.vm.tick()?);
    assert!(page.paint()?.unwrap().text == ["leavingJobTimer", "old"]);
    assert!(!page.vm.tick()?);
    Ok(())
}

pub fn replacement() -> Result<(), Failure> {
    let mut page = Page::open("<p id=out>new</p>")?;
    assert!(!page.vm.tick()?);
    page.vm
        .eval("setTimeout(() => { document.getElementById('out').textContent += 'Page'; })")?;
    assert!(page.vm.tick()?);
    assert!(!page.vm.tick()?);
    let frame = page.paint()?.ok_or(Failure::Script)?;
    let reference = Page::open("<p>newPage</p>")?
        .paint()?
        .ok_or(Failure::Script)?;
    // Reuse the old element ID and compare every channel against an
    // independent static document. Neither old mutation may appear.
    assert_eq!(frame.text, ["newPage"]);
    assert!(frame == reference);
    assert!(page.paint()?.is_none());
    assert!(page.dom.borrow().offline.submissions.is_empty());
    Ok(())
}
