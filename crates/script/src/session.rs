//! One compiled document driven by fixed inputs over private pipes.
use crate::page::Page;
use crate::runtime::Failure;
use crate::wire::{Action, HEADER, HEIGHT, Phase, Reply, Request, WIDTH};
use rquickjs::Function;
use std::cell::Cell;
use std::io::{self, ErrorKind, Read, Write};
use std::rc::Rc;
use std::time::Duration;

struct Fixture {
    page: &'static str,
    input: &'static str,
    /// Hold the thread inside the running callback, out of reach of the
    /// VM interrupt. Only killing the process can end this operation.
    stall: bool,
}

const LEAVING: &str = r#"<body style="margin:0"><p id="out">old</p>
<form id="post" action="/submit" method="post"><input name="tag" value="old"></form>
<script>
const arm = () => setTimeout(() => {
    const out = document.getElementById("out");
    out.textContent = "leaving";
    document.getElementById("post").requestSubmit();
    queueMicrotask(() => { out.textContent += "Job"; });
    setTimeout(() => { out.textContent += "Timer"; });
    running();
    for (;;) {}
});
</script>"#;

// Resolve the next click inside the compiled document. No target or
// selector comes from the pipe, including after the last row wraps.
const NEXT_ESSAY: &str = r##"(() => {
    const list = document.querySelector("#shelf");
    const titles = Array.from(list.querySelectorAll("button"));
    const current = list.querySelector("[data-selected]");
    const next = titles[(titles.indexOf(current) + 1) % titles.length];
    next.dispatchEvent(new Event("click", {bubbles: true}));
})()"##;

fn fixture(name: &str) -> Option<Fixture> {
    let (page, input, stall) = match name {
        "catalog" => (include_str!("../fixtures/catalog.html"), NEXT_ESSAY, false),
        "event" => (include_str!("../fixtures/event.html"), "fire()", false),
        "forms" => (
            include_str!("../fixtures/forms.html"),
            "submitForms()",
            false,
        ),
        "busy" => (LEAVING, "arm()", false),
        "stalled" => (LEAVING, "arm()", true),
        _ => return None,
    };
    Some(Fixture { page, input, stall })
}

fn next(input: &mut impl Read) -> Result<Option<Request>, Failure> {
    let mut bytes = [0; HEADER];
    // Closing the pipe between operations is an orderly stop. A partial
    // request has no meaning and must not reach the document.
    match input.read_exact(&mut bytes[..1]) {
        Err(error) if error.kind() == ErrorKind::UnexpectedEof => return Ok(None),
        result => result.map_err(|_| Failure::Unknown)?,
    }
    input
        .read_exact(&mut bytes[1..])
        .map_err(|_| Failure::Unknown)?;
    Request::decode(&bytes).map(Some).ok_or(Failure::Unknown)
}

fn send(reply: Reply, pixels: &[u8]) -> io::Result<()> {
    let mut output = io::stdout().lock();
    output.write_all(&reply.encode())?;
    output.write_all(pixels)?;
    output.flush()
}

pub fn run(name: &str) -> Result<(), Failure> {
    const { assert!(WIDTH == 320 && HEIGHT == 100) };
    let fixture = fixture(name).ok_or(Failure::Unknown)?;
    let mut input = io::stdin().lock();
    let Some(first) = next(&mut input)? else {
        return Ok(());
    };
    if first.action != Action::Open || first.operation != 1 {
        return Err(Failure::Unknown);
    }
    let active = Rc::new(Cell::new(first));
    let mut page = open(&fixture, active.clone())?;
    let mut ran = true;
    loop {
        // INVARIANT: paint only here, after the task and all of its promise
        // jobs. A failed task returns above without exposing partial edits.
        let pixels = page.paint()?.map(|frame| frame.pixels);
        let request = active.get();
        let (submissions, reads) = {
            let offline = &page.dom.borrow().offline;
            (offline.submissions.len() as u8, offline.reads as u8)
        };
        let reply = Reply {
            document: request.document,
            operation: request.operation,
            phase: Phase::Done,
            ran,
            painted: pixels.is_some(),
            submissions,
            reads,
        };
        send(reply, pixels.as_deref().unwrap_or_default()).map_err(|_| Failure::Unknown)?;
        let Some(request) = next(&mut input)? else {
            return Ok(());
        };
        // One process holds one document. Refuse a gap, a repeat or another
        // document before running anything on behalf of the request.
        if request.document != first.document
            || request.operation.checked_sub(1) != Some(active.get().operation)
        {
            return Err(Failure::Unknown);
        }
        active.set(request);
        ran = match request.action {
            Action::Open => return Err(Failure::Unknown),
            Action::Input => page.vm.eval(fixture.input).map(|()| true)?,
            Action::Turn => page.vm.tick()?,
        };
    }
}

fn open(fixture: &Fixture, active: Rc<Cell<Request>>) -> Result<Page, Failure> {
    let page = Page::open(fixture.page)?;
    let stall = fixture.stall;
    page.vm.task(|ctx| {
        let signal = Function::new(ctx.clone(), move || {
            let request = active.get();
            // This tells the host that a callback is on the stack. It has no
            // page data, and the operation still needs its own final reply.
            let reply = Reply {
                document: request.document,
                operation: request.operation,
                phase: Phase::Running,
                ran: false,
                painted: false,
                submissions: 0,
                reads: 0,
            };
            send(reply, &[])?;
            if stall {
                std::thread::sleep(Duration::from_secs(10));
            }
            Ok::<_, rquickjs::Error>(())
        })?;
        ctx.globals().set("running", signal)
    })?;
    Ok(page)
}
