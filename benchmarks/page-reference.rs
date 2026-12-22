//! A native oracle for the locally generated synthetic cost cases only.
use protocol::Operation;
use protocol::render::{self, Mode};
use std::io;

fn main() {
    let mode = match std::env::args().nth(1).as_deref() {
        Some("--page-sheets") => Mode::PageSheets,
        Some("--page-images") => Mode::PageImages,
        Some("--page") => Mode::Page,
        _ => panic!("unknown study mode"),
    };
    let op = Operation::new(1, 1, 3).unwrap();
    render::serve(mode, op, io::stdin().lock(), io::stdout().lock()).unwrap();
}
