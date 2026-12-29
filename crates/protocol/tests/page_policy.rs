use protocol::render::{self, Mode};
use protocol::{
    Error, Failure, Operation, PageAssembly, PageFrame, PageRequest, PageScan, Phase, Window,
};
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
fn unknown_policy_is_refused_and_meta_is_never_enabled() {
    assert!(PageAssembly::with_style_blocks(1, 2, WINDOW, vec![], 4).is_err());
    let mut request = PageRequest {
        window: WINDOW,
        style_blocks: 4,
        html: b"<meta http-equiv=Content-Security-Policy content='default-src none'>".to_vec(),
        resources: Default::default(),
    };
    assert_eq!(request.write(Vec::new(), id(1)), Err(Error::Unauthorized));
    for bits in 0..4 {
        request.style_blocks = bits;
        for mode in [Mode::PageSheets, Mode::PageImages, Mode::Page] {
            let reply = run(&request, mode, id(1));
            assert_eq!(
                PageFrame::read(&reply[..], id(1), WINDOW),
                Err(Error::Rejected(Failure::Document))
            );
        }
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
    assert_eq!(names.names, ["theme.css?abc123", "theme.css?v=2&theme=red"]);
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
    use protocol::References;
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
        assert!(!References::eligible(bad), "{bad:?}");
    }
    assert!(References::eligible(&format!("a?{}", "a".repeat(254))));
    assert!(!References::eligible(&format!("a?{}", "a".repeat(255))));
}
