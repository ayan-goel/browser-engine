//! One VM per run, with a heap, a stack and a time limit.
use crate::bridge::{Modules, install};
use crate::files::Files;
use crate::step::step;
use crate::{Limits, Notes};
use protocol::{Need, ScriptRequest};
use resources::Url;
use rquickjs::{CatchResultExt, Context, Function, Object, Runtime, context::intrinsic};
use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

const HEAP: usize = 64 * 1024 * 1024;
const STACK: usize = (512 - 16) * 1024;
/// Time that passes for the page's own timers, in milliseconds.
const PATIENCE: f64 = 4_000.;

/// Letters of text that make a page readable without its scripts, and the
/// script files that such a page may still wait for.
const COMPLETE: u32 = 1_000;
const FEW: usize = 16;

/// The same for the answer to one press.
const ANSWER: f64 = 1_000.;

const CLOSING: Duration = Duration::from_millis(500);

const MODEL: &[&str] = &[
    include_str!("../js/seal.js"),
    include_str!("../js/clock.js"),
    include_str!("../js/time.js"),
    include_str!("../js/events.js"),
    include_str!("../js/nodes.js"),
    include_str!("../js/text.js"),
    include_str!("../js/tree.js"),
    include_str!("../js/attributes.js"),
    include_str!("../js/elements.js"),
    include_str!("../js/html.js"),
    include_str!("../js/style.js"),
    include_str!("../js/sheets.js"),
    include_str!("../js/shown.js"),
    include_str!("../js/select.js"),
    include_str!("../js/observe.js"),
    include_str!("../js/tags.js"),
    include_str!("../js/fields.js"),
    include_str!("../js/media.js"),
    include_str!("../js/press.js"),
    include_str!("../js/markup.js"),
    include_str!("../js/document.js"),
    include_str!("../js/ranges.js"),
    include_str!("../js/url.js"),
    include_str!("../js/net.js"),
    include_str!("../js/xhr.js"),
    include_str!("../js/encode.js"),
    include_str!("../js/intl.js"),
    include_str!("../js/window.js"),
    include_str!("../js/main.js"),
    include_str!("../js/globals.js"),
];

type Builtins = (
    (
        intrinsic::Eval,
        intrinsic::Date,
        intrinsic::RegExpCompiler,
        intrinsic::RegExp,
        intrinsic::Json,
    ),
    (
        intrinsic::Proxy,
        intrinsic::MapSet,
        intrinsic::TypedArrays,
        intrinsic::Promise,
        intrinsic::WeakRef,
    ),
);

pub enum End {
    Needs(Vec<Need>),
    /// The document as it came.
    Kept,
    Document(String),
}

pub fn run(input: &ScriptRequest, limits: Limits, notes: &mut Notes) -> Result<End, String> {
    let begin = Instant::now();
    let page = Url::parse(&input.address).map_err(|_| "address")?;
    let files = Rc::new(Files::new(input, page));
    let runtime = Runtime::new().map_err(|e| e.to_string())?;
    runtime.set_memory_limit(HEAP);
    runtime.set_max_stack_size(STACK);
    runtime.set_loader(Modules(files.clone()), Modules(files.clone()));
    let end = begin + limits.run;
    // The page's code ends here. Reading the finished document gets a little
    // more, which the page cannot use, since no code of its own runs then.
    let limit = Rc::new(Cell::new(end));
    let clock = limit.clone();
    runtime.set_interrupt_handler(Some(Box::new(move || Instant::now() >= clock.get())));
    let context = Context::custom::<Builtins>(&runtime).map_err(|e| e.to_string())?;
    context.with(|ctx| {
        let host = install(&ctx, input, files.clone()).map_err(|e| e.to_string())?;
        let source = format!(
            "(function (host) {{\"use strict\";\n{}\n}})",
            MODEL.join("\n")
        );
        let model: Function = ctx
            .eval(source)
            .catch(&ctx)
            .map_err(|e| format!("model {e}"))?;
        let api: Object = model
            .call((host,))
            .catch(&ctx)
            .map_err(|e| format!("model {e}"))?;
        let call = |name: &str| api.get::<_, Function>(name);
        let err = |e: rquickjs::CaughtError<'_>| e.to_string();
        let ready: bool = call("open")
            .and_then(|f| f.call(()))
            .catch(&ctx)
            .map_err(err)?;
        let weigh = || call("weigh").and_then(|f| f.call::<_, u32>(()));
        notes.text[0] = weigh().catch(&ctx).map_err(err)?;
        let complete = notes.text[0] >= COMPLETE;
        let needs = || {
            // A page that arrived with its words gains little from a long
            // list of scripts, which would only hold it back.
            let all = files.scripts();
            match complete && all > FEW {
                true => End::Kept,
                false => End::Needs(files.needs()),
            }
        };
        if !ready {
            return Ok(needs());
        }
        call("plan")
            .and_then(|f| f.call::<_, ()>(()))
            .catch(&ctx)
            .map_err(err)?;
        drop(ctx.catch());
        let advance: Function = call("advance").map_err(|e| e.to_string())?;
        // Every press starts once the page has come to rest, as it did when
        // the person saw it. The page then gets time to answer.
        let mut presses = input.presses.iter();
        let mut patience = PATIENCE;
        loop {
            // A job that fails is one broken reaction. The page goes on.
            while Instant::now() < limit.get() && !matches!(step(&ctx), Ok(false)) {}
            if Instant::now() >= limit.get() {
                notes.stopped = true;
                break;
            }
            limit.set(end.min(Instant::now() + limits.task));
            match advance.call::<_, bool>((patience,)).catch(&ctx) {
                Ok(true) => {}
                Ok(false) => {
                    let Some(number) = presses.next() else { break };
                    let press = call("press").and_then(|f| f.call::<_, bool>((*number,)));
                    if !press.catch(&ctx).map_err(err)? {
                        return Ok(End::Kept);
                    }
                    patience += ANSWER;
                }
                // Only the time or heap limit gets past the page's guards.
                Err(e) => {
                    notes.reports.push(format!("stopped: {e}"));
                    notes.stopped = true;
                    break;
                }
            }
        }
        limit.set(Instant::now() + CLOSING);
        notes.text[1] = weigh().catch(&ctx).map_err(err)?;
        notes
            .reports
            .extend(api.get::<_, Vec<String>>("reports").unwrap_or_default());
        if api
            .get::<_, Function>("spent")
            .and_then(|f| f.call(()))
            .unwrap_or(true)
        {
            notes.stopped = true;
        }
        // A refusal that the page's code swallowed still cost it a job.
        #[cfg(feature = "reserved-vm")]
        if ctx.be_refused() {
            notes.stopped = true;
        }
        if !files.needs().is_empty() && !notes.stopped {
            return Ok(needs());
        }
        let html = call("close").and_then(|f| f.call((true,)));
        Ok(End::Document(html.catch(&ctx).map_err(err)?))
    })
}
