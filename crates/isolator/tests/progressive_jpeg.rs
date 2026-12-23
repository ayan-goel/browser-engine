#![cfg(feature = "embedded")]

use protocol::{
    Operation, PageFrame, PageRequest, RasterFrame, RasterRequest, Resource, Window, render::Mode,
};

macro_rules! fixture {
    ($name:literal) => {
        include_bytes!(concat!(
            "../../engine/src/image/jpeg/fixtures/",
            $name,
            ".jpg"
        ))
        .as_slice()
    };
}

fn render(mode: Mode, wire: u32, id: Operation, packet: &[u8]) -> Vec<u8> {
    let mut native = Vec::new();
    protocol::render::serve(mode, id, packet, &mut native).unwrap();
    let guest = isolator::serve(wire, id.ids(), packet).unwrap();
    assert_eq!(native, guest);
    guest
}

#[test]
fn all_three_images_match_native_frames_and_scrolled_bands() {
    let raster = RasterRequest {
        width: 19,
        height: 51,
        html: b"<style>body{margin:0}img{display:block}</style><img src=a><img src=b><img src=c>"
            .to_vec(),
        resources: [
            ("a", fixture!("gray")),
            ("b", fixture!("color")),
            ("c", fixture!("subsampled")),
        ]
        .map(|(key, bytes)| (key.into(), Resource::Image(bytes.to_vec())))
        .into(),
    };
    let id = Operation::new(1, 2, 3).unwrap();
    let mut packet = Vec::new();
    raster.write(&mut packet, id).unwrap();
    let output = render(Mode::Raster, 2, id, &packet);
    let frame = RasterFrame::read(output.as_slice(), id, 19, 51).unwrap();
    for (image, corner) in
        frame
            .rgba
            .chunks_exact(19 * 17 * 4)
            .zip([[4, 4, 4, 255], [4, 0, 18, 255], [4, 0, 94, 255]])
    {
        assert_eq!(&image[..4], corner);
    }

    let window = Window {
        width: 19,
        height: 21,
        offset: 30,
    };
    let page = PageRequest {
        window,
        html: raster.html,
        resources: raster.resources,
        style_blocks: 0,
    };
    packet.clear();
    page.write(&mut packet, id).unwrap();
    let output = render(Mode::Page, 8, id, &packet);
    let band = PageFrame::read(output.as_slice(), id, window).unwrap();
    assert_eq!(band.rgba, &frame.rgba[30 * 19 * 4..]);
}

#[test]
fn cumulative_scan_admission_has_an_exact_cutoff() {
    // Six names each cost 27 output blocks, 54 DC and 72 AC visits.
    // Vary only an ignored comment to straddle the unchanged work ceiling.
    let data = fixture!("color");
    let id = Operation::new(1, 2, 3).unwrap();
    for work in [262143, 262144, 262145] {
        let mut page = RasterRequest {
            width: 19,
            height: 102,
            html: b"<style>body{margin:0}img{display:block;width:19px;height:17px}</style>"
                .to_vec(),
            resources: Default::default(),
        };
        for index in 0..6 {
            let mut bytes = data.to_vec();
            if index == 5 {
                let extra = work - 6 * (data.len() + 153 * 256);
                let mut comment = vec![255, 254];
                comment.extend(u16::try_from(extra - 2).unwrap().to_be_bytes());
                comment.resize(extra, 0);
                bytes.splice(2..2, comment);
            }
            page.resources
                .insert(format!("i{index}"), Resource::Image(bytes));
            page.html.extend(format!("<img src=i{index}>").bytes());
        }
        let mut packet = Vec::new();
        page.write(&mut packet, id).unwrap();
        let mut native = Vec::new();
        protocol::render::serve(Mode::Raster, id, packet.as_slice(), &mut native).unwrap();
        let mut expected = RasterFrame::read(native.as_slice(), id, 19, 102)
            .unwrap()
            .rgba;
        let last = &mut expected[5 * 19 * 17 * 4..];
        assert_eq!(&last[..4], [4, 0, 18, 255]);
        if work > 262144 {
            last.fill(255);
        }
        let guest = isolator::serve(2, id.ids(), &packet).unwrap();
        assert_eq!(
            RasterFrame::read(guest.as_slice(), id, 19, 102)
                .unwrap()
                .rgba,
            expected
        );
    }
}
