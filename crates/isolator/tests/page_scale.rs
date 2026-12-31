//! Dense frames in the ordinary guest under its unchanged ceilings.
#![cfg(feature = "embedded")]

use protocol::render::{self, Mode};
use protocol::{Operation, PageFrame, PageRequest, Resource, Scale, Window};

fn id() -> Operation {
    Operation::new(7, 80, 900).unwrap()
}

/// Text in the document. Spaces fill the rest of the permitted length, since
/// that much markup would pass the limit on nodes first.
const PROSE: usize = 128 * 1024;

/// Prose, links, code and lists up to the exact document ceiling.
fn prose() -> PageRequest {
    let mut html = String::from("<title>Dense</title><link rel=stylesheet href=theme.css>");
    for n in 0.. {
        let part = format!(
            "<h2 class=head>Part {n}</h2><p>The engine reads each value once and keeps it with \
             its <a href=page-{n}>owner</a> so that a caller can replace the buffer \
             <em>without</em> another copy.</p><pre><code>let v{n} = read(\"key-{n}\");\n</code>\
             </pre><ul><li>One<li>Two</ul>"
        );
        if html.len() + part.len() > PROSE {
            break;
        }
        html += &part;
    }
    html += &" ".repeat(PageRequest::MAX_HTML - html.len());
    let css = "body{margin:0;font:16px serif;background:#fdfcf8}.head{border-bottom:1px solid #ccc}\
               pre{background:#f6f8fa;padding:8px}";
    PageRequest {
        window: Window {
            width: 2048,
            height: 2048,
            offset: 0,
        },
        style_blocks: 0,
        html: html.into_bytes(),
        resources: [("theme.css".into(), Resource::Sheet(css.into()))].into(),
    }
}

fn guest(request: &PageRequest, tenths: u8) -> Option<(Vec<u8>, Vec<u8>)> {
    let mut packet = Vec::new();
    request
        .write_scaled(&mut packet, id(), Scale::new(tenths).unwrap())
        .unwrap();
    let reply = isolator::serve(9, id().ids(), &packet).ok()?;
    Some((packet, reply))
}

#[test]
fn the_largest_dense_frames_match_the_native_engine() {
    let mut request = prose();
    let mut extent = 0;
    for _ in 0..3 {
        let (packet, reply) = guest(&request, 20).expect("within the fuel ceiling");
        let mut native = Vec::new();
        render::serve(Mode::PageScaled, id(), &packet[..], &mut native).unwrap();
        assert!(reply == native, "offset {}", request.window.offset);
        let frame = PageFrame::read(&reply[..], id(), request.window).unwrap();
        extent = frame.content_height;
        assert!(extent > 40_000);
        request.window.offset = if request.window.offset == 0 {
            extent / 2
        } else {
            extent - 2048
        };
    }
    assert!(extent > 0);
}

#[test]
fn work_that_only_a_plain_frame_can_afford_is_refused_when_dense() {
    // This box mixes every pixel on its own, so four times the pixels cost
    // four times the fuel. The session then asks for the plain frame.
    let mut request = prose();
    request.html = "<style>body{margin:0}div{height:400px;\
        --g:repeating-conic-gradient(rgba(9,9,9,.02),rgba(200,9,9,.02) 9deg);\
        background:var(--g),var(--g),var(--g),var(--g),var(--g),var(--g),var(--g),var(--g),var(--g)}</style>"
        .bytes()
        .chain("<div></div>".bytes())
        .collect();
    request.resources.clear();
    assert!(guest(&request, 20).is_none());
    request.window.width = 1024;
    request.window.height = 1024;
    let (_, reply) = guest(&request, 10).expect("a plain frame fits");
    assert!(PageFrame::read(&reply[..], id(), request.window).is_ok());
}

#[test]
fn a_dense_packet_needs_its_own_mode() {
    let request = prose();
    let (mut packet, _) = guest(&request, 20).unwrap();
    assert!(isolator::serve(8, id().ids(), &packet).is_err());
    packet[32] = 61;
    assert!(isolator::serve(9, id().ids(), &packet).is_err());
    let mut plain = Vec::new();
    request.write(&mut plain, id()).unwrap();
    assert!(isolator::serve(9, id().ids(), &plain).is_err());
}
