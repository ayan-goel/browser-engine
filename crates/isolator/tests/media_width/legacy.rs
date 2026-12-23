use super::*;

#[test]
fn layout_text_uses_the_packet_width() {
    for (width, label) in [(63, "short"), (64, "long"), (65, "long")] {
        let request = Request {
            width,
            html: b"<style>body{margin:0}b{display:none}@media (min-width:64px){\
                b{display:inline}i{display:none}}</style><i>short</i><b>long</b>"
                .to_vec(),
        };
        let mut input = Vec::new();
        request.write(&mut input, id(1)).unwrap();
        let reply = compare(Mode::Layout, 1, &input);
        let Reply::Frame(frame) = Reply::read(&reply[..], id(1)).unwrap() else {
            panic!("layout refused")
        };
        assert_eq!(frame.runs.len(), 1);
        assert_eq!(frame.runs[0].text, label);
    }
}

pub(super) fn check(request: &PageRequest, expected: &[&str], page: &PageFrame) {
    let mut packet = RasterRequest {
        width: request.window.width,
        height: request.window.height,
        html: request.html.clone(),
        resources: Default::default(),
    };
    for (phase, mode, wire, names) in [
        (Phase::Sheets, Mode::Sheets, 3, &["base"][..]),
        (Phase::Images, Mode::Images, 4, expected),
    ] {
        let mut bytes = Vec::new();
        Discovery {
            request: packet.clone(),
            phase,
        }
        .write(&mut bytes, id(wire))
        .unwrap();
        let reply = compare(mode, wire, &bytes);
        assert_eq!(
            References::read(&reply[..], id(wire), phase).unwrap().names,
            names
        );
        if phase == Phase::Sheets {
            packet
                .resources
                .insert("base".into(), Resource::Sheet(CSS.into()));
        }
    }
    packet.resources.clone_from(&request.resources);
    let mut input = Vec::new();
    packet.write(&mut input, id(2)).unwrap();
    let data = compare(Mode::Raster, 2, &input);
    let result = RasterFrame::read(&data[..], id(2), packet.width, packet.height).unwrap();
    assert!(result.rgba == page.rgba);
    for y in 0..packet.height {
        for x in 0..packet.width {
            assert_eq!(result.hit_test(x, y), page.hit_test(x, y));
        }
    }
}
