//! General pages in the ordinary interpreted guest under its real ceilings.
#![cfg(feature = "embedded")]

use protocol::render::{self, Mode};
use protocol::{Error, Operation, PageFrame, PageRequest, PageScan, Phase, Resource, Window};

const WINDOW: Window = Window {
    width: 1024,
    height: 1800,
    offset: 0,
};

fn id() -> Operation {
    Operation::new(7, 80, 900).unwrap()
}

/// Text in the document. Spaces fill the rest of the permitted length, since
/// that much markup would pass the limit on nodes first.
const PROSE: usize = 128 * 1024;

/// Mixed prose, links, code and lists up to the exact document ceiling.
fn document() -> Vec<u8> {
    let mut html = String::from(
        "<!doctype html><title>Reading  streams</title><link rel=stylesheet href=theme.css>",
    );
    for n in 0.. {
        let part = format!(
            "<section id=s{n}><h2 class=head>Part {n}</h2><p>The engine reads each value once \
             and keeps it with its <a href=page-{n}>owner</a> so that a caller can replace the \
             buffer <em>without</em> another copy.</p><pre><code><span class=k>let</span> v{n} = \
             read(<span class=s>\"key-{n}\"</span>);\n</code></pre><ul><li>One<li>Two</ul></section>"
        );
        if html.len() + part.len() > PROSE {
            break;
        }
        html += &part;
    }
    html += &" ".repeat(PageRequest::MAX_HTML - html.len());
    html.into_bytes()
}

fn request(window: Window) -> PageRequest {
    let css = "body{margin:0;font:16px serif}.head{border-bottom:1px solid #ccc}\
               pre{background:#f6f8fa;padding:8px}.k{color:#a01}.s{color:#036}";
    PageRequest {
        window,
        style_blocks: 0,
        html: document(),
        resources: [("theme.css".into(), Resource::Sheet(css.into()))].into(),
    }
}

#[test]
fn first_middle_and_last_windows_at_the_ceiling_match_the_native_engine() {
    let mut window = WINDOW;
    let mut height = None;
    // The first, a middle and the last window cover different paint work.
    for _ in 0..3 {
        let mut packet = Vec::new();
        request(window).write(&mut packet, id()).unwrap();
        let guest = isolator::serve(8, id().ids(), &packet).expect("within the fuel ceiling");
        let mut native = Vec::new();
        render::serve(Mode::Page, id(), &packet[..], &mut native).unwrap();
        assert!(guest == native, "offset {}", window.offset);
        let frame = PageFrame::read(&guest[..], id(), window).unwrap();
        assert_eq!(frame.title, "Reading streams");
        assert!(frame.hits.iter().any(|hit| hit.target.is_some()));
        let extent = *height.get_or_insert(frame.content_height);
        assert_eq!(frame.content_height, extent);
        assert!(extent > 20_000);
        window.offset = if window.offset == 0 {
            extent / 2
        } else {
            extent - u32::from(window.height)
        };
    }
    assert!(height.is_some_and(|extent| extent > 0));
}

#[test]
fn both_scans_fit_and_a_bad_page_is_a_typed_failure() {
    for (mode, phase) in [(6, Phase::Sheets), (7, Phase::Images)] {
        let mut request = request(WINDOW);
        if phase == Phase::Sheets {
            request.resources.clear();
        }
        let mut packet = Vec::new();
        PageScan { phase, request }
            .write(&mut packet, id())
            .unwrap();
        let reply = isolator::serve(mode, id().ids(), &packet).unwrap();
        let names = PageScan::read_names(&reply[..], id(), phase).unwrap().names;
        let expected: &[&str] = if mode == 6 { &["theme.css"] } else { &[] };
        assert_eq!(names, expected);
    }
    let mut request = request(WINDOW);
    request.html = "<div>".repeat(300).into_bytes();
    let mut packet = Vec::new();
    request.write(&mut packet, id()).unwrap();
    let reply = isolator::serve(8, id().ids(), &packet).unwrap();
    let result = PageFrame::read(&reply[..], id(), WINDOW);
    assert!(matches!(result, Err(Error::Rejected(_))));
    // The same packet cannot run under another operation or mode.
    assert!(isolator::serve(8, [7, 80, 901], &packet).is_err());
    assert!(isolator::serve(6, id().ids(), &packet).is_err());
}

#[test]
fn every_mode_rejects_the_first_byte_over_the_html_limit() {
    assert_eq!(PageRequest::MAX_HTML, 2 << 20);
    let mut request = request(WINDOW);
    request.resources.clear();
    let mut packet = Vec::new();
    request.write(&mut packet, id()).unwrap();
    // Keep both lengths consistent so only the HTML ceiling can refuse it.
    packet.push(b' ');
    let size = (packet.len() - 32) as u32;
    packet[28..32].copy_from_slice(&size.to_le_bytes());
    packet[41..45].copy_from_slice(&(PageRequest::MAX_HTML as u32 + 1).to_le_bytes());
    for tag in 1..=3 {
        packet[3] = tag;
        assert!(isolator::serve(u32::from(tag) + 5, id().ids(), &packet).is_err());
    }
}
