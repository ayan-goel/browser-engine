#![cfg(feature = "embedded")]

use protocol::{Operation, PageRequest, Window};

/// The renderer service paints on a dispatch thread with a 512 KiB stack.
/// Guest work must never consume native stack per step, in either profile.
#[test]
fn a_long_page_paints_within_a_service_thread_stack() {
    let row = "<p>Every guest step must leave the host stack where it found it.</p>";
    let request = PageRequest {
        window: Window {
            width: 320,
            height: 240,
            offset: 0,
        },
        style_blocks: 0,
        html: row.repeat(200).into_bytes(),
        resources: Default::default(),
    };
    let id = Operation::new(1, 1, 1).unwrap();
    let mut bytes = Vec::new();
    request.write(&mut bytes, id).unwrap();
    let paint = move || isolator::serve(8, id.ids(), &bytes).map(|frame| frame.len());
    let painted = std::thread::Builder::new()
        .stack_size(512 * 1024)
        .spawn(paint)
        .unwrap()
        .join()
        .unwrap();
    assert!(painted.unwrap() > 320 * 240 * 4);
}
