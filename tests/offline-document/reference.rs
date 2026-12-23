//! The host passes just a number. No page input or script VM is needed.
#![forbid(unsafe_code)]

#[path = "../tests/supervisor/reference.rs"]
mod reference;

use std::io::{self, Write};

fn main() {
    let number: u32 = std::env::args().nth(1).unwrap().parse().unwrap();
    let pixels = reference::frame(&format!("<p>Café {number}ABCD</p>"));
    assert_eq!(pixels.len(), 320 * 100 * 4);
    io::stdout().lock().write_all(&pixels).unwrap();
}
