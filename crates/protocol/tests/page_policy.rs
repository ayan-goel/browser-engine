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
