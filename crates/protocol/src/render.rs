//! The caller owns the transport. Only bounded messages describe document work.
#![forbid(unsafe_code)]
mod discover;
mod offers;
mod pictures;
mod preamble;
mod raster;
mod sheets;
mod weight;
use crate::{Error, Failure, Frame, Operation, Phase, Reply, Request, TextRun};
use engine::{
    css,
    html::{self, Document, NodeKind},
    styled,
};
use preamble::Preamble;
use std::io::{Read, Write};

#[derive(Clone, Copy)]
pub enum Mode {
    Layout,
    Raster,
    Sheets,
    Images,
    PageSheets,
    PageImages,
    Page,
    PageScaled,
    PagePanned,
}

/// A fixture document. A declaration outside its reviewed subset is an error.
fn static_document(bytes: &[u8]) -> Result<Document, Failure> {
    // INVARIANT: A direct raster request cannot rely on a previous scan.
    // Refuse unsupported policy and encoding declarations before the first
    // stylesheet callback, even if a hidden or late node supplies them.
    if matches!(bytes, [0xfe, 0xff, ..] | [0xff, 0xfe, ..]) {
        return Err(Failure::Document);
    }
    let doc = html::parse([bytes], None).map_err(|_| Failure::Document)?;
    let mut stack = vec![doc.root()];
    while let Some(id) = stack.pop() {
        let node = doc.get(id).ok_or(Failure::Document)?;
        stack.extend(node.children.iter().copied());
        let NodeKind::Element { name, attributes } = &node.kind else {
            continue;
        };
        if name == "base" {
            return Err(Failure::Document);
        }
        if name == "meta" {
            let unsupported = attributes.get("charset").is_some_and(|label| {
                let label = label.trim_ascii();
                !label.eq_ignore_ascii_case("utf-8") && !label.eq_ignore_ascii_case("utf8")
            });
            if unsupported || attributes.contains_key("http-equiv") {
                return Err(Failure::Document);
            }
        }
    }
    Ok(doc)
}

/// Public bytes are UTF-8 already, so an encoding they declare is history.
/// Like any browser, ignore what has no effect here instead of refusing.
fn page_document(bytes: &[u8]) -> Result<(Document, Preamble), Failure> {
    let mut doc = html::parse([bytes], None).map_err(|_| Failure::Document)?;
    // A policy counts wherever it stands, even inside a closed section.
    let mut preamble = Preamble::read(&doc);
    preamble.describe(&doc);
    preamble.sections = doc.fold();
    Ok((doc, preamble))
}

/// Both the response and the page can block inline styles. Neither can
/// restore what the other took away.
fn restrict(policy: &mut css::InlinePolicy, preamble: &Preamble) {
    let blocks = preamble.style_blocks();
    policy.block_elements |= blocks & 1 != 0;
    policy.block_attributes |= blocks & 2 != 0;
    // `Sheets` does this, before it moves any address in a sheet.
    policy.sheets_checked = true;
}

fn layout(request: Request) -> Reply {
    let Ok(document) = static_document(&request.html) else {
        return Reply::Failed(Failure::Document);
    };
    // Never resolve linked resources. Fixed advances isolate wrapping from
    // platform font access and keep geometry reproducible across test hosts.
    let (styles, _) = css::compute_for_width(
        &document,
        &|_| None,
        Default::default(),
        request.width.into(),
    );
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
        Mode::PageSheets => return discover::page(expected, Phase::Sheets, input, output),
        Mode::PageImages => return discover::page(expected, Phase::Images, input, output),
        Mode::Page | Mode::PageScaled | Mode::PagePanned => {
            return raster::page(expected, input, output, mode);
        }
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
