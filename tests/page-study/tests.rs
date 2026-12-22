use super::*;
use protocol::render::{self, Mode};

fn feed(page: &mut Page, step: i32) -> Result<i32> {
    let (status, url, body): (i32, &str, &[u8]) = match step {
        1 => (1, "color.html", include_bytes!("../fixtures/color.html")),
        2 => (2, "color.css", include_bytes!("../fixtures/color.css")),
        9 => (8, "pattern.png", include_bytes!("../fixtures/pattern.png")),
        10 => (9, "pattern.jpg", include_bytes!("../fixtures/pattern.jpg")),
        11 => (10, "pattern.gif", include_bytes!("../fixtures/pattern.gif")),
        3 => return page.advance(step, 404, &[], &[]),
        -3..=-1 => {
            let mut output = Vec::new();
            let mode = match step {
                -1 => Mode::Sheets,
                -2 => Mode::Images,
                _ => Mode::Raster,
            };
            let id = Operation::new(2, 1, (-step) as u64).unwrap();
            render::serve(mode, id, page.packet.as_slice(), &mut output).unwrap();
            return page.advance(step, 0, &[], &output);
        }
        _ => panic!("Unexpected action"),
    };
    let address = format!("https://fixture.test/{url}");
    page.advance(step, status, address.as_bytes(), body)
}

#[test]
fn exact_service_sequence_reaches_the_redirected_frame_once() {
    let mut page = Page::default();
    for (op, next) in [
        (1, -1),
        (-1, 2),
        (2, -2),
        (-2, 9),
        (9, 10),
        (10, 11),
        (11, 3),
        (3, -3),
        (-3, 0),
    ] {
        assert_eq!(feed(&mut page, op), Ok(next));
        assert_eq!(page.packet.is_empty(), next >= 0);
    }
    assert!(feed(&mut page, 1).is_err());
}

#[test]
fn response_order_role_and_limits_are_terminal() {
    for (op, status, url, size) in [
        (1, 2, "https://fixture.test/color.html", 1),
        (1, 1, "https://other.test/color.html", 1),
        (2, 2, "https://fixture.test/color.css", 1),
        (1, 1, "https://fixture.test/color.html", 2049),
    ] {
        let mut page = Page::default();
        assert!(
            page.advance(op, status, url.as_bytes(), &vec![0; size])
                .is_err()
        );
        assert!(feed(&mut page, 1).is_err());
    }
    let mut page = Page::default();
    feed(&mut page, 1).unwrap();
    assert!(page.advance(-1, 0, &[], b"truncated").is_err());
    assert!(feed(&mut page, 1).is_err());
}

#[test]
fn only_the_completed_exchange_exposes_the_checked_pixel_buffer() {
    let mut page = Page::default();
    for step in [1, -1, 2, -2, 9, 10, 11, 3, -3] {
        assert!(page.display().is_none());
        feed(&mut page, step).unwrap();
    }
    let (address, frame) = page.display().unwrap();
    assert_eq!(address.as_str(), "https://fixture.test/color.html");
    assert_eq!(frame.rgba.len(), 1024 * 1800 * 4);
    assert!(feed(&mut page, 1).is_err());
    assert!(page.display().is_none());
}
