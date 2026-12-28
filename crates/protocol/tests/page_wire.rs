//! Every byte that selects a v4 decoder, allocation or window is checked.
use protocol::{
    Error, Failure, HitRegion, Operation, PageAssembly, PageFrame, PageRequest, PageScan, Phase,
    RasterRequest, References, Resource, Window,
};
use resources::MediaType;

// Header, window, height, title length and a six-byte title.
const PIXELS: usize = 32 + 8 + 4 + 2 + 6;

const WINDOW: Window = Window {
    width: 2,
    height: 3,
    offset: 0x0001_0203,
};

fn id() -> Operation {
    Operation::new(1, 2, 3).unwrap()
}

fn request() -> PageRequest {
    PageRequest {
        window: WINDOW,
        style_blocks: 0,
        html: b"<p>x".to_vec(),
        resources: [
            ("a".into(), Resource::Sheet("p{}".into())),
            ("b".into(), Resource::Image(vec![255])),
        ]
        .into(),
    }
}

fn frame() -> PageFrame {
    PageFrame {
        pan: None,
        window: WINDOW,
        content_height: 70_000,
        title: "Tab é".into(),
        rgba: vec![255; 24],
        hits: vec![HitRegion {
            left: 0,
            top: 1,
            right: 2,
            bottom: 3,
            target: Some("next#part".into()),
        }],
    }
}

fn encoded() -> Vec<u8> {
    let mut bytes = Vec::new();
    frame().write(&mut bytes, id()).unwrap();
    bytes
}

fn read(bytes: &[u8]) -> Result<PageFrame, Error> {
    PageFrame::read(bytes, id(), WINDOW)
}

#[test]
fn both_directions_require_exact_identity_role_length_and_eof() {
    let mut input = Vec::new();
    request().write(&mut input, id()).unwrap();
    assert_eq!(&input[..4], b"BE\x04\x03");
    assert_eq!(PageRequest::read(&input[..], id()), Ok(request()));
    let output = encoded();
    assert_eq!(&output[..4], b"BE\x04\x06");
    assert_eq!(read(&output), Ok(frame()));
    assert!(RasterRequest::read(&input[..], id()).is_err());
    for mut packet in [input, output] {
        let rejected = |bytes: &[u8]| {
            assert!(PageRequest::read(bytes, id()).is_err());
            assert!(read(bytes).is_err());
        };
        for n in 0..packet.len() {
            rejected(&packet[..n]);
        }
        for offset in [0, 1, 2, 3, 4, 12, 20, 28, 31] {
            packet[offset] ^= 255;
            rejected(&packet);
            packet[offset] ^= 255;
        }
        packet.push(0);
        rejected(&packet);
    }
}

#[test]
fn a_reply_must_match_the_requested_window_and_stay_opaque() {
    // Width, height and offset sit at 32, 34 and 36. The last pixel byte
    // before the hit record is an alpha channel.
    for at in [32, 34, 36, 39, PIXELS + 23] {
        let mut bytes = encoded();
        bytes[at] ^= 1;
        assert_eq!(read(&bytes), Err(Error::Malformed), "{at}");
    }
    let mut tall = encoded();
    tall[40..44].copy_from_slice(&((1u32 << 20) + 1).to_le_bytes());
    assert_eq!(read(&tall), Err(Error::Limit));
}

#[test]
fn regions_cannot_leave_the_frame_or_name_a_remote_target() {
    let start = PIXELS + 24;
    // Move each edge past the frame, invert a rectangle, then corrupt text.
    for (at, value) in [(start + 4, 3), (start + 6, 4), (start, 2), (start + 2, 3)] {
        let mut bytes = encoded();
        bytes[at] = value;
        assert_eq!(read(&bytes), Err(Error::Limit), "{at}");
    }
    for value in [b':', b'?', 0, 255] {
        let mut bytes = encoded();
        bytes[start + 11] = value;
        assert_eq!(read(&bytes), Err(Error::Malformed), "{value}");
    }
}

#[test]
fn declared_sizes_are_refused_before_their_bodies_are_read() {
    let mut huge = encoded();
    huge[28..32].copy_from_slice(&u32::MAX.to_le_bytes());
    // The reader would report a short body if it tried to consume one.
    assert_eq!(read(&huge[..32]), Err(Error::Limit));
    for window in [
        Window { width: 0, ..WINDOW },
        Window {
            height: 2049,
            ..WINDOW
        },
        Window {
            offset: (1 << 20) + 1,
            ..WINDOW
        },
    ] {
        let mut page = request();
        page.window = window;
        assert_eq!(page.write(Vec::new(), id()), Err(Error::Limit));
    }
    let mut page = request();
    page.html = vec![b'x'; PageRequest::MAX_HTML + 1];
    assert_eq!(page.write(Vec::new(), id()), Err(Error::Limit));
    page.html.pop();
    let mut bytes = Vec::new();
    page.write(&mut bytes, id()).unwrap();
    assert_eq!(PageRequest::read(&bytes[..], id()), Ok(page));
    bytes[41..45].copy_from_slice(&(PageRequest::MAX_HTML as u32 + 1).to_le_bytes());
    assert_eq!(PageRequest::read(&bytes[..], id()), Err(Error::Limit));
}

#[test]
fn failures_are_typed_and_empty() {
    for (reason, tag) in [(Failure::Document, 7), (Failure::Layout, 8)] {
        let mut bytes = Vec::new();
        PageFrame::write_failure(&mut bytes, id(), &reason).unwrap();
        assert_eq!(bytes[3], tag);
        let scan = PageScan::read_names(&bytes[..], id(), Phase::Sheets);
        assert_eq!(read(&bytes), Err(Error::Rejected(reason)));
        assert!(matches!(scan, Err(Error::Rejected(_))));
        bytes.push(0);
        assert_eq!(read(&bytes), Err(Error::Malformed));
        bytes[28] = 1;
        assert_eq!(read(&bytes), Err(Error::Malformed));
    }
}

#[test]
fn names_cannot_change_phase_or_exceed_their_bounds() {
    let names = References {
        names: vec!["a.css".into(), "b/c.css".into()],
    };
    let mut bytes = Vec::new();
    PageScan::write_names(&names, &mut bytes, id(), Phase::Sheets).unwrap();
    let read = |bytes: &[u8], phase| PageScan::read_names(bytes, id(), phase);
    assert_eq!(read(&bytes, Phase::Sheets), Ok(names));
    assert_eq!(read(&bytes, Phase::Images), Err(Error::Unauthorized));
    let mut remote = bytes.clone();
    remote[34] = b':';
    assert_eq!(read(&remote, Phase::Sheets), Err(Error::Malformed));
    bytes[28..32].copy_from_slice(&(64 * 258 + 1u32).to_le_bytes());
    assert_eq!(read(&bytes[..32], Phase::Sheets), Err(Error::Limit));
}

#[test]
fn one_manifest_admits_only_its_own_operations_and_names() {
    let op = |n| Operation::new(1, 2, n).unwrap();
    let names = |list: &[&str]| References {
        names: list.iter().map(|s| s.to_string()).collect(),
    };
    let mut page = PageAssembly::new(1, 2, WINDOW, b"<p>".to_vec()).unwrap();
    assert!(page.begin(Phase::Images, op(40)).is_err());
    assert!(
        page.begin(Phase::Sheets, Operation::new(1, 3, 40).unwrap())
            .is_err()
    );
    page.begin(Phase::Sheets, op(40)).unwrap();
    assert!(page.accept(op(41), names(&[])).is_err());
    page.accept(op(40), names(&["a.css"])).unwrap();
    assert!(page.attach("b.css", MediaType::Css, vec![]).is_err());
    page.attach("a.css", MediaType::Css, b"p{}".to_vec())
        .unwrap();
    // A shared launcher counter may skip numbers but never go back.
    assert!(page.begin(Phase::Images, op(40)).is_err());
    let scan = page.begin(Phase::Images, op(90)).unwrap();
    assert_eq!(scan.request.resources.len(), 1);
    page.accept(op(90), names(&["x.png"])).unwrap();
    page.omit("x.png").unwrap();
    let mut packet = page.finish().unwrap();
    packet.window.offset = 2048;
    packet.write(Vec::new(), op(91)).unwrap();
}

#[test]
fn a_title_cannot_hide_controls_or_borrow_other_fields() {
    // Set the length, then damage the text and its encoding in place.
    for (at, value) in [(44, 7), (44, 0), (45, 255), (46, b'\n'), (51, b'x')] {
        let mut bytes = encoded();
        bytes[at] = value;
        assert!(read(&bytes).is_err(), "{at}");
    }
    let mut page = frame();
    page.title = "x".repeat(513);
    assert_eq!(page.write(Vec::new(), id()), Err(Error::Limit));
    page.title = "\u{202e}gpj".into();
    assert_eq!(page.write(Vec::new(), id()), Err(Error::Malformed));
}
