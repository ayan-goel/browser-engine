use super::{Failure, Vm};
use crate::page::Page;
use std::rc::Rc;

pub fn check() -> Result<(), Failure> {
    order()?;
    validation()?;
    capacity()?;
    turns()?;
    retirement()
}

fn order() -> Result<(), Failure> {
    let vm = Vm::new()?;
    vm.eval(include_str!("timer_turns.js"))?;
    // Check each boundary separately. A bulk drain could hide callbacks
    // running together in one task or jobs deferred to a later turn.
    let mut trace = String::new();
    for suffix in ["ZJ", "T0", "K", "ZJ", "A1M", "B1", "C1", "D1", "A2P", "E2"] {
        assert!(vm.tick()?);
        trace.push_str(suffix);
        assert_eq!(vm.task(|ctx| ctx.eval::<String, _>("trace"))?, trace);
    }
    assert!(!vm.tick()?);
    Ok(())
}

fn validation() -> Result<(), Failure> {
    let vm = Vm::new()?;
    vm.eval(
        r#"
        const last = Number.MAX_SAFE_INTEGER;
        const fail = () => { throw Error(); };
        function refused(kind, action) {
            try { action(); } catch (error) {
                if (error instanceof kind) return;
            }
            throw Error();
        }
        for (const register of [setTimeout, setInterval]) {
            for (const value of [null, "fail()", {}, 0]) {
                refused(TypeError, () => register(value));
            }
            for (const delay of [NaN, Infinity, -Infinity, 0.5, "1", null, last + 1, -last - 1]) {
                refused(TypeError, () => register(fail, delay));
            }
        }
        let trace = "";
        setTimeout(() => {
            for (const register of [setTimeout, setInterval]) {
                refused(RangeError, () => register(fail, 2));
            }
            setTimeout(() => { trace += "T"; }, 1);
        }, last - 1);
        const edge = setInterval(() => {
            trace += "I";
            clearInterval(edge);
        }, last);
        "#,
    )?;
    vm.drain_timers()?;
    vm.eval("if (trace !== 'IT') throw Error()")?;

    // Refused inputs must leave the entire queue available.
    vm.eval("for (let i = 0; i < 1000; i++) setTimeout(fail, 0)")?;

    let vm = Vm::new()?;
    vm.eval("setInterval(() => {}, Number.MAX_SAFE_INTEGER)")?;
    assert!(matches!(vm.tick(), Err(Failure::Timers)));
    Ok(())
}

fn capacity() -> Result<(), Failure> {
    let vm = Vm::new()?;
    vm.eval("for (let i = 0; i < 999; i++) setInterval(() => {}, 1)")?;
    vm.eval("const last = setTimeout(() => {}, 1)")?;
    vm.eval("clearInterval(last); clearTimeout(last); setInterval(() => {}, 1)")?;
    assert!(matches!(
        vm.eval("setInterval(() => {})"),
        Err(Failure::Timers)
    ));

    // Both guards must count the running interval. Exposed registrations
    // and promises created directly by the VM have separate counters.
    for source in [
        "setInterval(() => { for (let i = 0; i < 1000; i++) queueMicrotask(() => {}); })",
        "setInterval(() => { for (let i = 0; i < 1000; i++) new Promise(() => {}); })",
    ] {
        let vm = Vm::new()?;
        vm.eval(source)?;
        assert!(matches!(vm.tick(), Err(Failure::Jobs)));
    }

    let vm = Vm::new()?;
    vm.eval(
        r#"let count = 0;
        const id = setInterval(() => {
            for (let i = 0; i < 999; i++) queueMicrotask(() => count++);
            clearInterval(id);
            queueMicrotask(() => count++);
        }, 0);"#,
    )?;
    assert!(vm.tick()?);
    assert!(!vm.tick()?);
    vm.eval("if (count !== 1000) throw Error()")
}

fn turns() -> Result<(), Failure> {
    let vm = Vm::new()?;
    vm.eval("let count = 0; setInterval(() => { if (++count > 1000) throw Error(); }, 0)")?;
    for _ in 0..999 {
        assert!(vm.tick()?);
    }
    vm.eval("if (count !== 999) throw Error()")?;
    assert!(vm.tick()?);
    vm.eval("if (count !== 1000) throw Error()")?;
    assert!(matches!(vm.tick(), Err(Failure::Timers)));

    let vm = Vm::new()?;
    vm.eval("setInterval(() => { queueMicrotask(() => {}); throw Error(); })")?;
    assert!(matches!(vm.tick(), Err(Failure::Script)));
    assert!(vm.runtime.is_job_pending());
    Ok(())
}

fn retirement() -> Result<(), Failure> {
    let mut page = Page::open(
        r#"<p id="out">old</p><script>
        setInterval(node => { node.textContent += "Tick"; }, 1, document.getElementById("out"));
        </script>"#,
    )?;
    let old = Rc::downgrade(&page.dom);
    assert!(page.vm.tick()?);
    assert_eq!(page.paint()?.ok_or(Failure::Mismatch)?.text, ["oldTick"]);
    // Retire a still-live interval with a DOM argument. The next page
    // reuses the element ID but must start with its own empty queue.
    drop(page);
    assert!(old.upgrade().is_none());
    let mut fresh = Page::open("<p id=out>new</p>")?;
    assert!(!fresh.vm.tick()?);
    assert_eq!(fresh.paint()?.ok_or(Failure::Mismatch)?.text, ["new"]);
    Ok(())
}
