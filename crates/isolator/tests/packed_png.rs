#![cfg(feature = "embedded")]

use protocol::{
    Operation, PageFrame, PageRequest, RasterFrame, RasterRequest, Resource, Window, render::Mode,
};

// Fixed PNG streams keep both renderers independent of a runtime encoder.
// Each is five pixels wide with nonzero low padding and one zlib stream.
const MONO: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 5, 0, 0, 0, 1, 1, 0, 0,
    0, 0, 62, 133, 89, 94, 0, 0, 0, 10, 73, 68, 65, 84, 120, 156, 99, 88, 15, 0, 0, 177, 0, 176,
    89, 11, 62, 194, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
];
const INDEXED: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 5, 0, 0, 0, 1, 2, 3, 0,
    0, 0, 107, 144, 140, 96, 0, 0, 0, 9, 80, 76, 84, 69, 255, 0, 0, 0, 255, 0, 0, 0, 255, 45, 74,
    205, 138, 0, 0, 0, 2, 116, 82, 78, 83, 0, 128, 155, 43, 78, 24, 0, 0, 0, 11, 73, 68, 65, 84,
    120, 156, 99, 144, 168, 7, 0, 0, 178, 0, 152, 232, 126, 112, 186, 0, 0, 0, 0, 73, 69, 78, 68,
    174, 66, 96, 130,
];
const GRAY: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 5, 0, 0, 0, 1, 4, 0, 0,
    0, 0, 246, 101, 214, 46, 0, 0, 0, 2, 116, 82, 78, 83, 0, 8, 120, 72, 69, 10, 0, 0, 0, 12, 73,
    68, 65, 84, 120, 156, 99, 228, 40, 111, 0, 0, 1, 142, 1, 1, 140, 155, 8, 213, 0, 0, 0, 0, 73,
    69, 78, 68, 174, 66, 96, 130,
];

fn compare(mode: Mode, wire: u32, id: Operation, packet: &[u8]) -> Vec<u8> {
    let mut native = Vec::new();
    protocol::render::serve(mode, id, packet, &mut native).unwrap();
    let guest = isolator::serve(wire, id.ids(), packet).unwrap();
    assert_eq!(native, guest);
    guest
}

#[test]
fn packed_images_paint_at_intrinsic_size_in_both_protocols() {
    let request = RasterRequest {
        width: 5,
        height: 3,
        html: b"<style>body{margin:0}img{display:block}</style>\
               <img src=a><img src=b><img src=c>"
            .to_vec(),
        resources: [("a", MONO), ("b", INDEXED), ("c", GRAY)]
            .map(|(name, data)| (name.into(), Resource::Image(data.to_vec())))
            .into(),
    };
    let id = Operation::new(1, 2, 3).unwrap();
    let mut packet = Vec::new();
    request.write(&mut packet, id).unwrap();
    let frame = RasterFrame::read(&compare(Mode::Raster, 2, id, &packet)[..], id, 5, 3).unwrap();

    // The palette maps 0 to transparent red, 1 to half-green and 2 to blue.
    // The Sub-filtered gray row keys out sample 8 before scaling.
    let white = [255; 4];
    let black = [0, 0, 0, 255];
    let green = [127, 255, 127, 255];
    let expected = [
        [white, black, white, black, white],
        [white, green, [0, 0, 255, 255], white, green],
        [black, white, [119, 119, 119, 255], white, white],
    ];
    assert_eq!(frame.rgba, expected.as_flattened().as_flattened());

    let window = Window {
        width: 5,
        height: 2,
        offset: 1,
    };
    let page = PageRequest {
        window,
        html: request.html,
        resources: request.resources,
        style_blocks: 0,
    };
    packet.clear();
    page.write(&mut packet, id).unwrap();
    let band = PageFrame::read(&compare(Mode::Page, 8, id, &packet)[..], id, window).unwrap();
    assert_eq!(band.rgba, &frame.rgba[20..]);
}

// A 2000 by 1043 one-bit black image expands to 261,793 filtered bytes.
// Only the length of a private ancillary chunk changes between cases.
fn dense(extra: usize) -> Vec<u8> {
    let mut png = vec![
        137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 7, 208, 0, 0, 4, 19, 1,
        0, 0, 0, 0, 20, 215, 143, 83,
    ];
    let padding: &[u8] = match extra {
        0 => &[0, 0, 0, 4, 118, 112, 65, 103, 0, 0, 0, 0, 12, 99, 229, 193],
        1 => &[
            0, 0, 0, 5, 118, 112, 65, 103, 0, 0, 0, 0, 0, 62, 109, 126, 78,
        ],
        2 => &[
            0, 0, 0, 6, 118, 112, 65, 103, 0, 0, 0, 0, 0, 0, 67, 88, 238, 100,
        ],
        _ => unreachable!(),
    };
    png.extend(padding);
    png.extend([
        0, 0, 1, 21, 73, 68, 65, 84, 120, 156, 237, 193, 1, 13, 0, 0, 0, 194, 160, 247, 79, 109,
        14, 55, 160,
    ]);
    png.resize(png.len() + 253, 0);
    png.extend([
        224, 208, 0, 254, 206, 0, 1, 102, 169, 125, 35, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96,
        130,
    ]);
    assert_eq!(png.len() + 261_793, 262_143 + extra);
    png
}

#[test]
fn packed_work_is_bounded_before_expansion() {
    let id = Operation::new(1, 2, 3).unwrap();
    for extra in 0..=2 {
        let request = RasterRequest {
            width: 1,
            height: 1,
            html: b"<body style='margin:0'><img style='display:block' src=i>".to_vec(),
            resources: [("i".into(), Resource::Image(dense(extra)))].into(),
        };
        let mut packet = Vec::new();
        request.write(&mut packet, id).unwrap();
        let mut native = Vec::new();
        protocol::render::serve(Mode::Raster, id, &packet[..], &mut native).unwrap();
        let black = [0, 0, 0, 255];
        assert_eq!(
            RasterFrame::read(&native[..], id, 1, 1).unwrap().rgba,
            black
        );
        let guest = isolator::serve(2, id.ids(), &packet).unwrap();
        let frame = RasterFrame::read(&guest[..], id, 1, 1).unwrap();
        assert_eq!(frame.rgba, if extra == 2 { [255; 4] } else { black });
    }
}
