use super::*;
use protocol::{Operation, PageRequest, Window};

#[test]
fn page_paint_requires_the_exact_v4_fixture_and_two_partial_samples() {
    let request = PageRequest {
        window: Window {
            width: 320,
            height: 240,
            offset: 0,
        },
        style_blocks: 0,
        html: HTML.to_vec(),
        resources: Default::default(),
    };
    let mut bytes = Vec::new();
    request
        .write(&mut bytes, Operation::new(1, 32, 32).unwrap())
        .unwrap();
    let paused =
        pause_page(&bytes).unwrap_or_else(|error| report_drift(&bytes, PAGE_PAUSE, 8, error));
    let [before, after] = paused.counts;
    eprintln!("v4 painted pixels {before}, {after}");
    assert!(before >= 16 && before < after && after < PIXELS as u32);
    for index in [2, 3, 4, 12, 20, 28, 32, 34, 36, 40, 41, 45] {
        bytes[index] ^= 1;
        assert!(pause_page(&bytes).is_err());
        bytes[index] ^= 1;
    }
    assert!(pause_page(&bytes[..bytes.len() - 1]).is_err());
    bytes.push(0);
    assert!(pause_page(&bytes).is_err());
}
