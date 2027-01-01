//! Sheets that other sheets import, from the scans to the pixels.
use protocol::render::{self, Mode};
use protocol::{Error, Operation, PageAssembly, PageFrame, PageScan, Phase, References, Window};
use resources::MediaType;

const WINDOW: Window = Window {
    width: 10,
    height: 50,
    offset: 0,
};

fn id(n: u64) -> Operation {
    Operation::new(1, 2, n).unwrap()
}

/// Ask the real renderer and return the names the manifest still wants.
fn scan(page: &mut PageAssembly, phase: Phase, n: u64) -> Vec<String> {
    let mode = match phase {
        Phase::Sheets => Mode::PageSheets,
        Phase::Images => Mode::PageImages,
    };
    let (mut packet, mut reply) = (Vec::new(), Vec::new());
    let scan = page.begin(phase, id(n)).unwrap();
    scan.write(&mut packet, id(n)).unwrap();
    render::serve(mode, id(n), &packet[..], &mut reply).unwrap();
    let names = PageScan::read_names(&reply[..], id(n), phase).unwrap();
    page.accept(id(n), names.clone()).unwrap();
    names.names
}

fn attach(page: &mut PageAssembly, sheets: &[(&str, &str)]) {
    for (name, css) in sheets {
        let css = css.as_bytes().to_vec();
        page.attach(name, MediaType::Css, css).unwrap();
    }
}

#[test]
fn imported_sheets_are_found_in_rounds_and_apply_in_their_place() {
    let html = b"<style>@import 'inline.css';@import url(print.css) print;p{height:10px;margin:0}\
        body{margin:0}</style><link rel=stylesheet href=s/a.css><p id=a><p id=b><p id=c><p id=d><p id=e>";
    let mut page = PageAssembly::new(1, 2, WINDOW, html.to_vec()).unwrap();
    assert_eq!(scan(&mut page, Phase::Sheets, 1), ["s/a.css", "inline.css"]);
    attach(
        &mut page,
        &[
            (
                "s/a.css",
                "@charset 'utf-8';@import 'b.css';@import url(\"c.css\") layer(low);\
                 @import 'gone.css' supports(display:odd);#a{background:#f00}#b{background:#0f0}",
            ),
            ("inline.css", "#c{background:#00f}"),
        ],
    );
    assert!(page.can_repeat());
    assert_eq!(scan(&mut page, Phase::Sheets, 2), ["s/b.css", "s/c.css"]);
    // A sheet that imports the first one again ends by itself.
    attach(
        &mut page,
        &[
            ("s/b.css", "@import 'a.css';#a,#d{background:#0ff}"),
            ("s/c.css", "#d{background:#f00}#e{background:#ff0}"),
        ],
    );
    assert!(scan(&mut page, Phase::Images, 3).is_empty());
    let (mut packet, mut reply) = (Vec::new(), Vec::new());
    let request = page.finish().unwrap();
    request.write(&mut packet, id(4)).unwrap();
    render::serve(Mode::Page, id(4), &packet[..], &mut reply).unwrap();
    let frame = PageFrame::read(&reply[..], id(4), WINDOW).unwrap();
    let colors: Vec<_> = (0..5)
        .map(|row| &frame.rgba[(row * 100 + 50) * 4..][..3])
        .collect();
    // The importing sheet beats what it imports, and a layer loses to both.
    assert_eq!(
        colors,
        [
            [255, 0, 0],
            [0, 255, 0],
            [0, 0, 255],
            [0, 255, 255],
            [255, 255, 0]
        ]
    );
}

#[test]
fn rounds_are_bounded_and_never_ask_twice() {
    let mut page = PageAssembly::new(1, 2, WINDOW, b"<p>x".to_vec()).unwrap();
    let list = |names: &[&str]| References {
        names: names.iter().map(|name| (*name).into()).collect(),
    };
    for (n, asked, wanted) in [
        (1, &["a.css", "lost.css"][..], &["a.css", "lost.css"][..]),
        (2, &["lost.css", "b.css"], &["b.css"]),
        (3, &["a.css"], &[]),
    ] {
        page.begin(Phase::Sheets, id(n)).unwrap();
        page.accept(id(n), list(asked)).unwrap();
        for name in wanted {
            assert_eq!(page.next_name(), Some(*name));
            page.omit(name).unwrap();
        }
        assert_eq!(page.next_name(), None);
    }
    assert!(!page.can_repeat());
    let again = page.begin(Phase::Sheets, id(4)).err();
    assert_eq!(again, Some(Error::Unauthorized));
    page.begin(Phase::Images, id(5)).unwrap();
    page.accept(id(5), list(&[])).unwrap();
    let late = page.begin(Phase::Sheets, id(6)).err();
    assert_eq!(late, Some(Error::Unauthorized));
}
