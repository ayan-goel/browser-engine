//! Run with the ordinary release guest embedded in the native Wasmi host.
#![cfg(feature = "embedded")]

use protocol::render::{self, Mode};
use protocol::{Operation, RasterFrame, RasterRequest, Resource};
use std::process::Command;

fn sample(name: &str) -> Resource {
    let output = Command::new("python3")
        .args(["../../tests/protocol-images.py", "--sample", name])
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output.stderr);
    Resource::Image(output.stdout)
}

fn request(html: &str) -> RasterRequest {
    RasterRequest {
        width: 156,
        height: 72,
        html: format!("<body style='margin:0'>{html}").into_bytes(),
        resources: Default::default(),
    }
}

fn raster(request: &RasterRequest, interpreted: bool) -> RasterFrame {
    let id = Operation::new(1, 2, 3).unwrap();
    let mut packet = Vec::new();
    request.write(&mut packet, id).unwrap();
    let bytes = if interpreted {
        isolator::serve(2, id.ids(), &packet).unwrap()
    } else {
        // Separate native control. Never retry a failed guest call.
        let mut bytes = Vec::new();
        render::serve(Mode::Raster, id, packet.as_slice(), &mut bytes).unwrap();
        bytes
    };
    RasterFrame::read(bytes.as_slice(), id, request.width, request.height).unwrap()
}

fn compare_solid(name: &str, color: [u8; 4]) {
    let mut page = request(
        "<a href='story'>Read</a><br><a href='photo'><img src=big alt=Missing></a>\
         <br><img src=small width=12 height=6>",
    );
    page.resources.insert(
        "small".into(),
        Resource::Image(include_bytes!("../../../tests/fixtures/pattern.png").to_vec()),
    );
    let missing = raster(&page, true);
    for link in ["story", "photo"] {
        let hit = missing
            .hits
            .iter()
            .find(|h| h.target.as_deref() == Some(link))
            .unwrap();
        assert_eq!(missing.hit_test(hit.left, hit.top), Some(link));
        // A link rectangle alone would not prove that the text was painted.
        assert!(
            (hit.top..hit.bottom).any(|y| (hit.left..hit.right).any(|x| {
                let offset = 4 * usize::from(y * page.width + x);
                missing.rgba[offset..offset + 4] != [255; 4]
            }))
        );
    }
    assert!(
        missing
            .rgba
            .chunks_exact(4)
            .any(|p| p == [239, 106, 68, 255])
    );

    page.resources.insert("big".into(), sample(name));
    let native = raster(&page, false);
    // The native image extends beyond both viewport edges. A single
    // matching shade in antialiased text would be a weak control.
    assert_eq!(&native.rgba[native.rgba.len() - 4..], &color);
    let actual = raster(&page, true);
    assert!(actual.rgba == missing.rgba);
    assert_eq!(actual.hits, missing.hits);
}

#[test]
fn solid_png() {
    compare_solid("png", [32, 32, 32, 255]);
}

#[test]
fn solid_jpeg() {
    compare_solid("jpeg", [128, 128, 128, 255]);
}

#[test]
fn solid_gif() {
    compare_solid("gif", [255, 0, 0, 255]);
}

#[test]
fn dense_images_near_the_estimate_still_paint() {
    // Each sample uses over 85% of the estimate in its own fresh guest.
    // A 1x1 viewport separates decoding cost from display size.
    for (name, color) in [
        ("near-png", [32, 32, 32, 255]),
        ("near-jpeg", [128, 128, 128, 255]),
        ("near-gif", [255, 0, 0, 255]),
    ] {
        let mut page = request("<img style='display:block' src=i>");
        page.width = 1;
        page.height = 1;
        page.resources.insert("i".into(), sample(name));
        assert_eq!(raster(&page, true).rgba, color, "{name}");
    }
}

#[test]
fn cache_hits_are_free_but_aliases_share_the_work_budget() {
    // Each name expands 90,000 indices. Two fit even with the repeated
    // reference but the third must match the missing resource control.
    let mut page = request(
        "<style>img{display:block;width:1px;height:1px}</style>\
         <img src=a><img src=a><img src=b><img src=c>",
    );
    let red = sample("medium");
    for name in ["a", "b"] {
        page.resources.insert(name.into(), red.clone());
    }
    for malformed in [false, true] {
        if malformed {
            // The failed first name still spends work, once. The second
            // name must paint and the third must still fall back.
            let Resource::Image(bytes) = page.resources.get_mut("a").unwrap() else {
                unreachable!()
            };
            bytes.pop();
        }
        let expected = raster(&page, true);
        let row = 4 * usize::from(page.width);
        for (i, line) in expected.rgba.chunks_exact(row).take(3).enumerate() {
            let color = if malformed && i < 2 {
                [255; 4]
            } else {
                [255, 0, 0, 255]
            };
            assert_eq!(&line[..4], &color);
        }
        page.resources.insert("c".into(), red.clone());
        let actual = raster(&page, true);
        assert!(actual.rgba == expected.rgba);
        assert_eq!(actual.hits, expected.hits);
        page.resources.remove("c");
    }
}

// Only the first pixel is red. All other pixels reveal the background.
fn corner(width: u16, height: u16) -> Resource {
    let mut bytes = b"GIF89a".to_vec();
    bytes.extend(width.to_le_bytes());
    bytes.extend(height.to_le_bytes());
    bytes.extend([0x80, 0, 0, 255, 0, 0, 0, 0, 0]);
    bytes.extend([b',', 0, 0, 0, 0, 1, 0, 1, 0, 0, 2, 2, 0x44, 1, 0, b';']);
    Resource::Image(bytes)
}

#[test]
fn sparse_screens_still_reach_the_full_store_with_mixed_codecs() {
    // Reproduce ADR 065 at 10x10. Rows 0–4 leave four bytes. Row 5 needs
    // eight, row 6 fits exactly and row 7 is another distinct name.
    let mut page = request("");
    page.width = 10;
    page.height = 10;
    for (i, image) in [
        corner(3999, 4001),
        corner(4000, 4000),
        corner(3779, 408),
        Resource::Image(include_bytes!("../../../tests/fixtures/pattern.jpg").to_vec()),
        Resource::Image(include_bytes!("../../../tests/fixtures/pattern.png").to_vec()),
        corner(2, 1),
        corner(1, 1),
        corner(1, 1),
    ]
    .into_iter()
    .enumerate()
    {
        let name = format!("i{i}");
        let tag = format!("<img style='display:block;width:1px;height:1px' src='{name}'>");
        page.html.extend(tag.as_bytes());
        page.resources.insert(name, image);
    }
    let frame = raster(&page, true).rgba;
    let first = |row: usize| <[u8; 3]>::try_from(&frame[row * 40..row * 40 + 3]).unwrap();
    // One pixel averages each whole picture. A single red pixel only tints
    // a large screen, and the two photographs settle near their mean.
    for row in 0..3 {
        assert!(
            first(row)[1] > 240 && first(row)[0] == 255,
            "{row}: {:?}",
            first(row)
        );
    }
    for row in 3..5 {
        let [r, g, b] = first(row);
        assert!(r > g && g > b && b < 200, "{row}: {:?}", first(row));
    }
    // Row 5 no longer fits, row 6 does and row 7 is refused again.
    assert_eq!(
        [first(5), first(6), first(7)],
        [[255; 3], [255, 0, 0], [255; 3]]
    );
}
