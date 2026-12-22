//! The caller owns the transport. Only bounded messages describe document work.
#![forbid(unsafe_code)]
mod discover;
mod raster;
use crate::{Error, Failure, Frame, Operation, Phase, Reply, Request, TextRun};
use engine::{css, html, styled};
use std::io::{Read, Write};

#[derive(Clone, Copy)]
pub enum Mode {
    Layout,
    Raster,
    Sheets,
    Images,
}

fn layout(request: Request) -> Reply {
    let Ok(document) = html::parse([request.html.as_slice()], None) else {
        return Reply::Failed(Failure::Document);
    };
    // Never resolve linked resources. Fixed advances isolate wrapping from
    // platform font access and keep geometry reproducible across test hosts.
    let styles = css::compute(&document, &|_| None);
    let scene = styled::layout(&document, &styles, request.width.into(), &|text, _| {
        text.chars().count() as f64 * 10.
    });
    let runs = scene
        .runs
        .into_iter()
        .map(|run| TextRun {
            x: run.x,
            y: run.y,
            width: run.width,
            height: run.height,
            text: run.text,
        })
        .collect();
    Reply::Frame(Frame {
        height: scene.height,
        runs,
    })
}

pub fn serve(
    mode: Mode,
    expected: Operation,
    input: impl Read,
    mut output: impl Write,
) -> Result<(), Error> {
    // The launcher determines the mode. A payload cannot select a decoder
    // or opt into more capable processing by changing its own header.
    match mode {
        Mode::Sheets => return discover::serve(expected, Phase::Sheets, input, output),
        Mode::Images => return discover::serve(expected, Phase::Images, input, output),
        Mode::Raster => return raster::serve(expected, input, output),
        Mode::Layout => {}
    }
    let request = Request::read(input, expected)?;
    match layout(request).write(&mut output, expected) {
        // Only preflight failure leaves the pipe untouched. Never append a
        // fallback response after an I/O failure or incomplete write.
        Err(Error::Limit) => Reply::Failed(Failure::Layout).write(&mut output, expected)?,
        result => result?,
    }
    output.flush()?;
    Ok(())
}
