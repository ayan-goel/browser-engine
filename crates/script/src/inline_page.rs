//! One bounded document in a dedicated study process. Its only output
//! after readiness is a complete frame, with no commands or diagnostics.
#![deny(unsafe_code)]

#[cfg(any(feature = "unconfined-test", feature = "denial-root-test"))]
compile_error!("The inline worker must use the full confinement check.");

mod admission;
#[cfg(test)]
#[path = "public/handoff.rs"]
mod handoff;
#[cfg(test)]
#[path = "public/pipeline.rs"]
mod pipeline;
// These shared modules also expose operations for the interactive local
// reader. The one-shot worker has no event pipe or local file protocol.
#[cfg(test)]
#[path = "public/checks.rs"]
mod checks;
#[allow(dead_code)]
#[path = "local/confine.rs"]
mod confine;
#[path = "public/continuity.rs"]
mod continuity;
#[path = "public/document.rs"]
mod document;
#[allow(dead_code)]
mod dom;
#[allow(dead_code)]
#[path = "local/fields.rs"]
mod offline;
#[allow(dead_code)]
mod runtime;
#[path = "public/streams.rs"]
mod streams;
#[path = "public/wire.rs"]
mod wire;

use engine::{
    css,
    image::Images,
    paint::{Painter, View as Canvas},
    styled,
};
use rquickjs::{Function, Persistent};
use runtime::{Failure, Vm};
use std::{
    io::{self, Read, Write},
    process::ExitCode,
};
use wire::{Binding, View};

fn arguments(mut args: impl Iterator<Item = String>) -> Option<Binding> {
    let mut number = || {
        let raw = args.next()?;
        let value = raw.parse::<u64>().ok()?;
        (value.to_string() == raw).then_some(value)
    };
    let view = View::new(
        number()?,
        number()?,
        number()?.try_into().ok()?,
        number()?.try_into().ok()?,
        number()?.try_into().ok()?,
    )?;
    let binding = Binding::new(view, number()?.try_into().ok()?, number()?.try_into().ok()?)?;
    args.next().is_none().then_some(binding)
}

fn run() -> Result<(), Failure> {
    let binding = arguments(std::env::args().skip(1)).ok_or(Failure::Unknown)?;
    // Reject a misdirected stream before writing even a readiness record.
    // The launcher still owns peer identity and descriptor provenance.
    if !streams::valid() {
        return Err(Failure::Mismatch);
    }
    // INVARIANT: no readiness, page read or VM before the sandbox denials,
    // descriptor limits and independent wall watchdog all succeed.
    let _watch = confine::enter_while(continuity::watcher())?;
    let mut output = io::stdout().lock();
    output
        .write_all(&binding.ready())
        .and_then(|_| output.flush())
        .map_err(|_| Failure::Unknown)?;
    render(binding, io::stdin().lock(), &mut output)
}

fn render(binding: Binding, input: impl Read, out: &mut impl Write) -> Result<(), Failure> {
    let page = binding.receive(input).ok_or(Failure::Document)?;
    let dom = dom::Dom::new(page.document);
    let vm = Vm::for_page()?;
    let unhandled = vm.track_rejections();
    let ready = vm.task(|ctx| {
        let installed = dom::install(ctx.clone(), dom.clone());
        // Break the temporary binding cycle even on failed installation.
        // Keep only the bound event driver, never the private DOM handles.
        let handles = offline::take(&dom);
        installed?;
        let offline::Handles(api) = handles.ok_or(rquickjs::Error::Unknown)?;
        let setup: Function = api.restore(&ctx)?.get("documentEvents")?;
        let driver: Function = setup.call(())?;
        Ok(Persistent::save(&ctx, driver))
    })?;
    for source in page.scripts {
        let completed = vm.turn(|ctx| ctx.eval::<(), _>(source))?;
        if completed.is_none() || unhandled.get() != 0 {
            return Err(Failure::Script);
        }
    }
    // Separate turns drain microtasks after each event. Page-created
    // events can invoke listeners but cannot advance the native sequence.
    for step in ["interactive", "DOMContentLoaded", "complete"] {
        let done = vm.turn(|ctx| ready.clone().restore(&ctx)?.call::<_, ()>((step,)))?;
        if done.is_none() || unhandled.get() != 0 {
            return Err(Failure::Script);
        }
    }
    drop(ready);
    // The first-frame clock never advances. Each due callback drains
    // its own microtasks and consumes one of the VM's bounded turns.
    // Do not publish earlier edits if a later callback fails.
    loop {
        let fired = vm.fire(0)?.ok_or(Failure::Script)?;
        if unhandled.get() != 0 {
            return Err(Failure::Script);
        }
        if !fired {
            break;
        }
    }
    // Retire future deadlines before layout. Inserted scripts cannot
    // add to the original source snapshot.
    drop(vm);
    let (width, height, scale) = binding.dimensions();
    let css_width = f64::from(width) / f64::from(scale);
    let doc = &dom.borrow().document;
    let styles = css::compute_for_width(doc, &|_| None, page.styles, css_width).0;
    let mut painter = Painter::new().map_err(|_| Failure::Document)?;
    let scene = styled::layout(doc, &styles, css_width, &|text, font| {
        painter.measure(text, font)
    });
    if !(0. ..=1_048_576.).contains(&scene.height) {
        return Err(Failure::Document);
    }
    let view = Canvas {
        width: width.into(),
        height: height.into(),
        scale: scale.into(),
        scroll: 0.,
        focus: None,
    };
    let pixels = painter
        .render(&scene, &Images::default(), view)
        .map_err(|_| Failure::Document)?;
    if pixels.len() != binding.pixel_bytes() {
        return Err(Failure::Mismatch);
    }
    out.write_all(&binding.frame_header())
        .and_then(|_| out.write_all(&pixels))
        .and_then(|_| out.flush())
        .map_err(|_| Failure::Unknown)
}

fn main() -> ExitCode {
    // Neither a script exception nor a panic may write source to stderr.
    std::panic::set_hook(Box::new(|_| {}));
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => ExitCode::from(reason as u8),
    }
}
