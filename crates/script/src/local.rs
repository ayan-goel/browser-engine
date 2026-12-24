//! Serve one run over private pipes, one operation at a time.
use crate::runtime::Failure;
use std::io::{self, ErrorKind, Read, Write};

mod confine;
mod page;
mod pick;
mod wire;

use page::Page;
use wire::{Action, REQUEST, Reply, Request};

/// Closing the pipe between operations is an orderly stop.
fn first_byte(input: &mut impl Read, byte: &mut [u8]) -> Result<bool, Failure> {
    match input.read_exact(byte) {
        Err(error) if error.kind() == ErrorKind::UnexpectedEof => Ok(false),
        result => result.map(|()| true).map_err(|_| Failure::Unknown),
    }
}

fn next(
    input: &mut impl Read,
    watch: &confine::Watch,
) -> Result<Option<(Request, String)>, Failure> {
    let mut bytes = [0; REQUEST];
    if !first_byte(input, &mut bytes[..1])? {
        return Ok(None);
    }
    // The clock covers the rest of the message, the work and the reply. A
    // host that stalls halfway cannot leave a partly served operation.
    watch.arm();
    let mut fill = |target: &mut [u8]| input.read_exact(target).map_err(|_| Failure::Unknown);
    fill(&mut bytes[1..])?;
    // INVARIANT: the length was bounded by decode before this allocation.
    let request = Request::decode(&bytes).ok_or(Failure::Unknown)?;
    let mut body = vec![0; request.length];
    fill(&mut body)?;
    let text = String::from_utf8(body).map_err(|_| Failure::Unknown)?;
    Ok(Some((request, text)))
}

fn send(reply: Reply, pixels: &[u8]) -> Result<(), Failure> {
    let mut output = io::stdout().lock();
    output
        .write_all(&reply.encode())
        .and_then(|()| output.write_all(pixels))
        .and_then(|()| output.flush())
        .map_err(|_| Failure::Unknown)
}

pub fn run(ticket: &str) -> Result<(), Failure> {
    let document = ticket.parse::<u32>().map_err(|_| Failure::Unknown)?;
    if document == 0 || document.to_string() != ticket {
        return Err(Failure::Unknown);
    }
    // INVARIANT: prove confinement before announcing readiness. The host
    // withholds the page text until this exact reply arrives.
    let watch = confine::enter()?;
    send(Reply::ready(document), &[])?;
    watch.rest();

    let mut input = io::stdin().lock();
    let Some((request, source)) = next(&mut input, &watch)? else {
        return Ok(());
    };
    if request.document != document || request.operation != 1 || request.action != Action::Open {
        return Err(Failure::Unknown);
    }
    let mut page = Page::open(&source, request)?;
    drop(source);
    let mut operation = 1;
    loop {
        // Paint only here, after the task and all of its jobs. A limit
        // returned above without publishing any of its partial edits.
        let (reply, pixels) = page.finish()?;
        send(reply, &pixels)?;
        drop(pixels);
        watch.rest();
        let Some((request, text)) = next(&mut input, &watch)? else {
            return Ok(());
        };
        // A gap, a repeat or another run number is never recoverable.
        operation += 1;
        if request.document != document || request.operation != operation {
            return Err(Failure::Unknown);
        }
        page.act(request, &text)?;
    }
}
