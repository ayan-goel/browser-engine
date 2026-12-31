//! The size a picture declares, read without decoding any of it. Layout
//! needs every size and paint needs only the pictures in view.
use super::{gif, jpeg, png, webp};

pub fn measure(bytes: &[u8]) -> Option<(u32, u32)> {
    let little = |at: usize| Some(u16::from_le_bytes([*bytes.get(at)?, *bytes.get(at + 1)?]));
    let size = if bytes.starts_with(png::SIGNATURE) {
        let side = |at: usize| Some(u32::from_be_bytes(*bytes.get(at..)?.first_chunk()?));
        (side(16)?, side(20)?)
    } else if gif::SIGNATURES.iter().any(|s| bytes.starts_with(s)) {
        (little(6)?.into(), little(8)?.into())
    } else if bytes.starts_with(jpeg::SIGNATURE) {
        frame(&bytes[2..])?
    } else if webp::is(bytes) {
        webp::measure(bytes)?
    } else {
        return None;
    };
    (size.0 > 0 && size.1 > 0).then_some(size)
}

/// Walk the segments of a JPEG up to its frame.
fn frame(mut data: &[u8]) -> Option<(u32, u32)> {
    loop {
        let [0xff, kind, rest @ ..] = data else {
            return None;
        };
        if *kind == 0xff {
            data = &data[1..];
            continue;
        }
        let length = usize::from(u16::from_be_bytes(*rest.first_chunk()?));
        if matches!(kind, 0xc0..=0xc2) {
            let [_, _, _, h1, h2, w1, w2, ..] = *rest else {
                return None;
            };
            let side = |a, b| u32::from(u16::from_be_bytes([a, b]));
            return Some((side(w1, w2), side(h1, h2)));
        }
        if length < 2 || *kind == 0xda {
            return None;
        }
        data = rest.get(length..)?;
    }
}

#[cfg(test)]
#[test]
fn declared_sizes_match_the_decoded_pictures() {
    for bytes in [
        &include_bytes!("../../../../tests/fixtures/pattern.png")[..],
        include_bytes!("../../../../tests/fixtures/pattern.gif"),
        include_bytes!("../../../../tests/fixtures/pattern.jpg"),
        webp::PATTERN,
    ] {
        let mut images = super::Images::default();
        let index = images.decode(bytes).unwrap();
        let image = images.get(index).unwrap();
        assert_eq!(measure(bytes), Some((image.width, image.height)));
        for end in 0..bytes.len().min(64) {
            let _ = measure(&bytes[..end]);
        }
    }
    assert_eq!(measure(b"<svg width='4' height='4'/>"), None);
    assert_eq!(measure(b"\xff\xd8\xff\xe0\0\x01"), None);
}
