//! Bound the test reply independently and paint through real styled layout.
#![forbid(unsafe_code)]
use engine::image::Images;
use engine::paint::{Painter, View};
use engine::styled::Picture;
use engine::{css, html, styled};
use std::io::Read;

const MAX_REPLY: u64 = 8 + 2048 * 2048 * 4;

fn read(bytes: &[u8]) -> Option<(Images, Picture)> {
    if bytes.get(..4)? != b"RGBA" {
        return None;
    }
    let width = u32::from(u16::from_le_bytes(bytes.get(4..6)?.try_into().ok()?));
    let height = u32::from(u16::from_le_bytes(bytes.get(6..8)?.try_into().ok()?));
    if width > 2048 || height > 2048 {
        return None;
    }
    let mut images = Images::default();
    let index = images.insert_rgba(width, height, bytes.get(8..)?).ok()?;
    Some((
        images,
        Picture {
            index,
            width,
            height,
        },
    ))
}

fn main() {
    let mut bytes = Vec::new();
    std::io::stdin()
        .take(MAX_REPLY + 1)
        .read_to_end(&mut bytes)
        .unwrap();
    let (images, picture) = read(&bytes).unwrap();
    assert_eq!((picture.width, picture.height), (120, 60));
    let mut pinned = Images::default();
    let id = pinned
        .decode(include_bytes!("../fixtures/pattern.png"))
        .unwrap();
    assert_eq!(images.get(0).unwrap().rgba, pinned.get(id).unwrap().rgba);
    let doc=html::parse([b"<body style='margin:0'><a href=read><img src=local style='display:block;width:60px'></a>".as_slice()],None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let scene = styled::with_images(&doc, &styles, 60., &|_, _| 0., &|_| Some(picture));
    let mut painter = Painter::new().unwrap();
    let view = View {
        width: 60,
        height: 30,
        scroll: 0.,
        scale: 1.,
        focus: None,
    };
    let pixels = painter.render(&scene, &images, view).unwrap();
    for (i, row) in pixels.chunks_exact(240).enumerate() {
        let expected = [
            [239, 106, 68, 255],
            [249, 200, 78, 255],
            [30, 118, 138, 255],
        ][i / 10];
        assert_eq!(row, expected.repeat(60));
        assert_eq!(scene.hit_test(59.5, i as f64 + 0.5), Some(0));
    }
    assert_eq!(scene.hit_test(60., 15.), None);
    assert_eq!(scene.hit_test(0., 30.), None);
    assert_eq!(
        painter
            .render_window(&scene, &images, View { height: 10, ..view }, 7)
            .unwrap(),
        pixels[7 * 240..17 * 240]
    );
    println!("Verified 28,800 RGBA bytes, intrinsic ratio, clipped band and link hits");
}

#[test]
fn check_dimensions_header_and_exact_end() {
    let mut bytes = b"RGBA\x01\0\x01\0\x11\x22\x33\x44".to_vec();
    for n in 0..bytes.len() {
        assert!(read(&bytes[..n]).is_none());
    }
    assert!(read(&bytes).is_some());
    bytes.push(0);
    assert!(read(&bytes).is_none());
    bytes.pop();
    for i in [0, 4, 5, 6, 7] {
        let mut changed = bytes.clone();
        changed[i] = if changed[i] == 0 { 9 } else { 0 };
        assert!(read(&changed).is_none());
    }
}
