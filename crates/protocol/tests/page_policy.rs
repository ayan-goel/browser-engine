use protocol::render::{self, Mode};
use protocol::{Error, Operation, PageAssembly, PageFrame, PageRequest, PageScan, Phase, Window};
use resources::MediaType;

const WINDOW: Window = Window {
    width: 20,
    height: 20,
    offset: 0,
};
const HTML: &[u8] = b"<link rel=stylesheet href=a.css><style>#one{display:none}body{background:#f00}</style>\
<body style='background:#00f'><img id=one src=x><img style='display:none' src=y><img id=three src=z>";

fn id(n: u64) -> Operation {
    Operation::new(1, 2, n).unwrap()
}

fn run(request: &PageRequest, mode: Mode, op: Operation) -> Vec<u8> {
    let mut packet = Vec::new();
    match mode {
        Mode::Page => request.write(&mut packet, op).unwrap(),
        Mode::PageSheets | Mode::PageImages => {
            let phase = if matches!(mode, Mode::PageSheets) {
                Phase::Sheets
            } else {
                Phase::Images
            };
            PageScan {
                phase,
                request: request.clone(),
            }
            .write(&mut packet, op)
            .unwrap();
        }
        _ => unreachable!(),
    }
    assert_eq!(packet[40], request.style_blocks);
    assert_eq!(&packet[41..45], &(request.html.len() as u32).to_le_bytes());
    let mut reply = Vec::new();
    render::serve(mode, op, &packet[..], &mut reply).unwrap();
    for invalid in [4, 8, 16, 32, 64, 128, 255] {
        packet[40] = invalid;
        let mut output = Vec::new();
        assert_eq!(
            render::serve(mode, op, &packet[..], &mut output),
            Err(Error::Unauthorized)
        );
        assert!(output.is_empty());
    }
    reply
}

#[test]
fn restrictions_survive_both_scans_and_the_final_packet() {
    for bits in 0..4 {
        let mut page = PageAssembly::with_style_blocks(1, 2, WINDOW, HTML.to_vec(), bits).unwrap();
        for (phase, mode, op) in [
            (Phase::Sheets, Mode::PageSheets, id(1)),
            (Phase::Images, Mode::PageImages, id(2)),
        ] {
            let scan = page.begin(phase, op).unwrap();
            assert_eq!(scan.request.style_blocks, bits);
            let reply = run(&scan.request, mode, op);
            let names = PageScan::read_names(&reply[..], op, phase).unwrap();
            if phase == Phase::Sheets {
                assert_eq!(names.names, ["a.css"]);
                page.accept(op, names).unwrap();
                page.attach(
                    "a.css",
                    MediaType::Css,
                    b"body{margin:0;height:20px;background:#0f0}#three{display:none}".to_vec(),
                )
                .unwrap();
            } else {
                let expected: &[&str] = match bits {
                    0 => &[],
                    1 => &["x"],
                    2 => &["y"],
                    _ => &["x", "y"],
                };
                assert_eq!(names.names, expected);
                page.accept(op, names).unwrap();
                for name in expected {
                    page.omit(name).unwrap();
                }
            }
        }
        let request = page.finish().unwrap();
        assert_eq!(request.style_blocks, bits);
        let reply = run(&request, Mode::Page, id(3));
        let frame = PageFrame::read(&reply[..], id(3), WINDOW).unwrap();
        let rgb = match bits {
            0 | 1 => [0, 0, 255],
            2 => [255, 0, 0],
            _ => [0, 255, 0],
        };
        assert_eq!(&frame.rgba[..3], &rgb);
    }
}

#[test]
fn unknown_policy_is_refused_and_meta_csp_only_removes_styles() {
    assert!(PageAssembly::with_style_blocks(1, 2, WINDOW, vec![], 4).is_err());
    let mut request = PageRequest {
        window: WINDOW,
        style_blocks: 4,
        html: b"<meta http-equiv=Content-Security-Policy content=\"style-src 'none'\">\
            <style>body{background:red}</style><body style='background:red'>"
            .to_vec(),
        resources: Default::default(),
    };
    assert_eq!(request.write(Vec::new(), id(1)), Err(Error::Unauthorized));
    for bits in 0..4 {
        request.style_blocks = bits;
        let reply = run(&request, Mode::Page, id(1));
        let frame = PageFrame::read(&reply[..], id(1), WINDOW).unwrap();
        assert_eq!(&frame.rgba[..3], &[255; 3]);
    }
}

#[test]
fn versioned_names_survive_both_scans_and_select_exact_sheet_bytes() {
    let html = br#"<link rel=stylesheet href='theme.css?abc123'>
        <link rel=stylesheet href='theme.css?v=2&amp;theme=red'>
        <link rel=stylesheet href='//elsewhere.test/leak.css?q'>
        <link rel=stylesheet href='theme.css?other' integrity='sha256-invalid'>
        <body><img id=hidden src='hide.png?123'><img src='/pic.png?v=3'>"#;
    let mut page = PageAssembly::with_style_blocks(1, 2, WINDOW, html.to_vec(), 0).unwrap();
    let sheets = page.begin(Phase::Sheets, id(1)).unwrap();
    let response = run(&sheets.request, Mode::PageSheets, id(1));
    let names = PageScan::read_names(&response[..], id(1), Phase::Sheets).unwrap();
    assert_eq!(
        names.names,
        [
            "theme.css?abc123",
            "theme.css?v=2&theme=red",
            "//elsewhere.test/leak.css?q"
        ]
    );
    page.accept(id(1), names).unwrap();
    assert!(page.attach("theme.css", MediaType::Css, vec![]).is_err());
    page.attach(
        "theme.css?abc123",
        MediaType::Css,
        b"#hidden{display:none}body{background:red}".to_vec(),
    )
    .unwrap();
    page.attach(
        "theme.css?v=2&theme=red",
        MediaType::Css,
        b"body{background:lime}".to_vec(),
    )
    .unwrap();
    page.omit("//elsewhere.test/leak.css?q").unwrap();
    let pictures = page.begin(Phase::Images, id(2)).unwrap();
    let response = run(&pictures.request, Mode::PageImages, id(2));
    let names = PageScan::read_names(&response[..], id(2), Phase::Images).unwrap();
    assert_eq!(names.names, ["/pic.png?v=3"]);
    page.accept(id(2), names).unwrap();
    page.omit("/pic.png?v=3").unwrap();
    let reply = run(&page.finish().unwrap(), Mode::Page, id(3));
    let frame = PageFrame::read(&reply[..], id(3), WINDOW).unwrap();
    assert_eq!(&frame.rgba[..3], &[0, 255, 0]);
}

#[test]
fn a_resource_query_never_adds_authority_or_bytes_to_the_limit() {
    let eligible = |name: &str| {
        let mut names = protocol::References::default();
        names.add(protocol::Grammar::Fixture, name).is_ok()
    };
    for bad in [
        "?v",
        "//site/x?a",
        "../x?a",
        "a?",
        "a?b#c",
        "a?foo/bar",
        "a?x\n",
        "a?b?c",
        "a?%00",
        "a?\\x",
    ] {
        assert!(!eligible(bad), "{bad:?}");
    }
    assert!(eligible(&format!("a?{}", "a".repeat(254))));
    assert!(!eligible(&format!("a?{}", "a".repeat(255))));
}

#[test]
fn declarations_without_an_effect_change_neither_names_nor_pixels() {
    let mut request = PageRequest {
        window: WINDOW,
        style_blocks: 3,
        html: vec![],
        resources: Default::default(),
    };
    for mode in [Mode::PageSheets, Mode::PageImages, Mode::Page] {
        let page = |declaration: &str| {
            format!(
                "<!doctype html><link rel=stylesheet href=a.css>{declaration}<p>Hello<img src=x>"
            )
        };
        request.html = page("").into_bytes();
        let expected = run(&request, mode, id(1));
        for declaration in [
            "<meta charset=latin1>",
            "<meta http-equiv=Content-Type content='text/html; charset=utf-16'>",
            "<meta http-equiv=refresh content='0;url=/elsewhere'>",
            "<meta http-equiv=X-UA-Compatible content='IE=edge'>",
            "<meta http-equiv=set-cookie content='a=b'>",
        ] {
            request.html = page(declaration).into_bytes();
            assert_eq!(run(&request, mode, id(1)), expected, "{declaration}");
        }
    }
}

#[test]
fn a_base_moves_links_and_pictures_together() {
    let html = b"<base href=/docs/><a href=next.html style='display:block;height:9px'>x</a>\
        <img src=a.gif>";
    let mut page = PageAssembly::new(1, 2, WINDOW, html.to_vec()).unwrap();
    page.begin(Phase::Sheets, id(1)).unwrap();
    page.accept(id(1), Default::default()).unwrap();
    let scan = page.begin(Phase::Images, id(2)).unwrap();
    let reply = run(&scan.request, Mode::PageImages, id(2));
    let names = PageScan::read_names(&reply[..], id(2), Phase::Images).unwrap();
    assert_eq!(names.names, ["/docs/a.gif"]);
    page.accept(id(2), names).unwrap();
    page.omit("/docs/a.gif").unwrap();
    let reply = run(&page.finish().unwrap(), Mode::Page, id(3));
    let frame = PageFrame::read(&reply[..], id(3), WINDOW).unwrap();
    assert!(
        frame
            .hits
            .iter()
            .any(|hit| hit.target.as_deref() == Some("/docs/next.html"))
    );
}
