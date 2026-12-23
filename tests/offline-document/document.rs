use crate::page::Page;
use crate::runtime::Failure;
use crate::wire::FRAME;
use std::io::{self, Read, Write};

mod policy;

const LIMIT: usize = 16 * 1024;

fn read(input: &mut impl Read, document: u32) -> Result<String, Failure> {
    let mut header = [0; 16];
    input
        .read_exact(&mut header)
        .map_err(|_| Failure::Unknown)?;
    let length = u32::from_le_bytes(header[12..].try_into().unwrap()) as usize;
    if &header[..4] != b"DOC1"
        || header[4..8] != document.to_le_bytes()
        || header[8..12] != 1_u32.to_le_bytes()
        || !(1..=LIMIT).contains(&length)
    {
        return Err(Failure::Unknown);
    }
    // INVARIANT: the peer must surrender its only writer before any VM
    // can start. A trailing byte or a second document retires this worker.
    let mut body = vec![0; length];
    input.read_exact(&mut body).map_err(|_| Failure::Unknown)?;
    if !matches!(input.read(&mut [0]), Ok(0)) {
        return Err(Failure::Unknown);
    }
    String::from_utf8(body).map_err(|_| Failure::Unknown)
}

fn render(source: &str) -> Result<Vec<u8>, Failure> {
    let scripts = policy::scripts(source).ok_or(Failure::Unknown)?;
    let mut page = Page::load(source, Some(&scripts))?;
    page.vm.drain_timers()?;
    {
        let offline = &page.dom.borrow().offline;
        if offline.reads != 0 || !offline.submissions.is_empty() {
            return Err(Failure::Mismatch);
        }
    }
    let pixels = page.paint()?.ok_or(Failure::Script)?.pixels;
    if pixels.len() != FRAME || pixels.iter().skip(3).step_by(4).any(|&alpha| alpha != 255) {
        return Err(Failure::Mismatch);
    }
    Ok(pixels)
}

pub fn run(ticket: &str) -> Result<(), Failure> {
    let document = ticket.parse::<u32>().map_err(|_| Failure::Unknown)?;
    if document == 0 || document.to_string() != ticket {
        return Err(Failure::Unknown);
    }
    let source = read(&mut io::stdin().lock(), document)?;
    // Drop this document and its VM before any output. The host still
    // requires a timely normal exit and the complete reply through EOF.
    let pixels = render(&source)?;
    send(&mut io::stdout().lock(), document, &pixels).map_err(|_| Failure::Mismatch)
}

fn send(output: &mut impl Write, document: u32, pixels: &[u8]) -> io::Result<()> {
    output.write_all(b"PIX1")?;
    output.write_all(&document.to_le_bytes())?;
    output.write_all(&1_u32.to_le_bytes())?;
    output.write_all(&(FRAME as u32).to_le_bytes())?;
    output.write_all(pixels)?;
    output.flush()
}
