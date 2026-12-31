use super::{DecodeError, Images};

const PNG: &[u8] = include_bytes!("../../../../tests/fixtures/pattern.png");
const JPEG: &[u8] = include_bytes!("../../../../tests/fixtures/pattern.jpg");

#[test]
fn original_stripes_are_top_down_with_intrinsic_size() {
    let mut images = Images::default();
    assert_eq!(images.decode(PNG), Ok(0));
    let image = images.get(0).unwrap();
    assert_eq!(
        (image.width, image.height, image.rgba.len()),
        (120, 60, 28_800)
    );
    let colors = [
        [239, 106, 68, 255],
        [249, 200, 78, 255],
        [30, 118, 138, 255],
    ];
    for (i, pixel) in image.rgba.chunks_exact(4).enumerate() {
        assert_eq!(pixel, colors[i / (20 * 120)]);
    }
    assert!(images.get(1).is_none());
}

#[test]
fn malformed_inputs_never_publish_partial_output() {
    let mut images = Images::default();
    assert_eq!(images.decode(PNG), Ok(0));
    for bytes in [b"bad jpeg".as_slice(), b"GIF00a", b"<svg/>", b""] {
        assert_eq!(images.decode(bytes), Err(DecodeError::Unsupported));
    }
    assert_eq!(images.decode(b"GIF89a"), Err(DecodeError::Malformed));
    for end in 8..PNG.len() {
        assert_eq!(images.decode(&PNG[..end]), Err(DecodeError::Malformed));
    }
    let mut broken = PNG.to_vec();
    let data = broken.windows(4).position(|tag| tag == b"IDAT").unwrap();
    broken[data + 7] ^= 1;
    assert_eq!(images.decode(&broken), Err(DecodeError::Malformed));
    assert_eq!(images.get(0).unwrap().width, 120);
    assert!(images.get(1).is_none());
    assert_eq!(images.decode(PNG), Ok(1));
}

#[test]
fn encoded_limit_precedes_format_detection() {
    let bytes = vec![0; (8 << 20) + 1];
    let mut images = Images::default();
    for end in [bytes.len() - 2, bytes.len() - 1] {
        assert_eq!(images.decode(&bytes[..end]), Err(DecodeError::Unsupported));
    }
    assert_eq!(
        images.decode(&bytes),
        Err(DecodeError::Limit("encoded bytes"))
    );
}

#[test]
fn dimensions_and_pixel_limits_are_inclusive() {
    use super::rgba_len;
    let limit = 128 << 20;
    assert_eq!(rgba_len(0, 5, limit), Err(DecodeError::Malformed));
    assert_eq!(rgba_len(1, 16383, limit), Ok(65532));
    assert_eq!(rgba_len(16384, 1, limit), Ok(65536));
    assert_eq!(
        rgba_len(1, 16385, limit),
        Err(DecodeError::Limit("dimensions"))
    );
    assert!(rgba_len(u32::MAX, u32::MAX, limit).is_err());
    assert_eq!(rgba_len(3999, 4000, limit), Ok(63_984_000));
    assert_eq!(rgba_len(4000, 4000, limit), Ok(64_000_000));
    assert_eq!(
        rgba_len(4001, 4000, limit),
        Err(DecodeError::Limit("pixels"))
    );
}

#[test]
fn only_successful_decodes_charge_the_owning_document() {
    // Seed the counter to exercise the real ceiling without retaining 128 MiB.
    let mut images = Images {
        live_bytes: (128 << 20) - 2 * 28_800,
        ..Images::default()
    };
    assert_eq!(images.decode(PNG), Ok(0));
    let mut corrupt = PNG.to_vec();
    corrupt[50] ^= 1;
    assert_eq!(images.decode(&corrupt), Err(DecodeError::Malformed));
    assert_eq!(images.decode(PNG), Ok(1));
    assert_eq!(images.live_bytes, 128 << 20);
    assert_eq!(
        images.decode(PNG),
        Err(DecodeError::Limit("document bytes"))
    );
    assert!(images.get(2).is_none());
    assert_eq!(Images::default().decode(PNG), Ok(0));
}

#[test]
fn tiny_images_cannot_exhaust_document_slots() {
    // Seed real entries to isolate the count limit from the pixel budget
    // without repeating the same decode one hundred thousand times.
    let mut images = Images::default();
    images.entries.resize_with(99_998, || {
        super::Entry::Bitmap(super::Image {
            width: 1,
            height: 1,
            rgba: vec![0; 4],
        })
    });
    images.live_bytes = images.entries.len() * 4;
    assert_eq!(images.decode(PNG), Ok(99_998));
    assert_eq!(images.decode(PNG), Ok(99_999));
    assert_eq!(images.decode(PNG), Err(DecodeError::Limit("image count")));
    assert!(images.get(100_000).is_none());
}

#[test]
fn mixed_formats_share_one_budget_and_rejected_scans_do_not_consume_ids() {
    let mut images = Images::default();
    assert_eq!(images.decode(PNG), Ok(0));
    assert_eq!(
        images.decode(&JPEG[..JPEG.len() - 1]),
        Err(DecodeError::Malformed)
    );
    assert_eq!(images.decode(JPEG), Ok(1));
    let gif = include_bytes!("../../../../tests/fixtures/pattern.gif");
    assert_eq!(images.decode(gif), Ok(2));
    assert_eq!(images.live_bytes, (120 * 60 + 90 * 60 + 4 * 3) * 4);
}

// A single red pixel on a transparent screen exercises real RGBA allocations
// without generating a screen-sized compressed fixture. The LZW codes are
// clear, index zero and end, packed least significant bit first.
fn red_corner(width: u16, height: u16) -> Vec<u8> {
    let mut bytes = b"GIF89a".to_vec();
    bytes.extend(width.to_le_bytes());
    bytes.extend(height.to_le_bytes());
    bytes.extend([0x80, 0, 0, 255, 0, 0, 0, 0, 0]);
    bytes.extend([b',', 0, 0, 0, 0, 1, 0, 1, 0, 0, 2, 2, 0x44, 1, 0, b';']);
    bytes
}

#[test]
fn mixed_frames_reach_the_real_store_limit_one_pixel_at_a_time() {
    let mut images = Images::default();
    // The nearest representable screen above 16 million is two pixels over.
    assert_eq!(
        images.decode(&red_corner(1206, 13267)),
        Err(DecodeError::Limit("pixels"))
    );
    // The first two screens are one pixel below and exactly at the pixel cap.
    // The third leaves room for the JPEG, PNG and one more RGBA pixel.
    for (index, (width, height)) in [(3999, 4001), (4000, 4000), (3779, 408)]
        .into_iter()
        .enumerate()
    {
        assert_eq!(images.decode(&red_corner(width, height)), Ok(index));
        let rgba = &images.get(index).unwrap().rgba;
        assert_eq!(rgba.len(), usize::from(width) * usize::from(height) * 4);
        assert_eq!(&rgba[..4], &[255, 0, 0, 255]);
        assert_eq!(&rgba[rgba.len() - 4..], &[0; 4]);
    }
    assert_eq!(images.decode(JPEG), Ok(3));
    assert_eq!(images.decode(PNG), Ok(4));
    assert_eq!(images.live_bytes, (128 << 20) - 4);

    let full = Err(DecodeError::Limit("document bytes"));
    assert_eq!(images.decode(&red_corner(2, 1)), full);
    let last = red_corner(1, 1);
    assert_eq!(
        images.decode(&last[..last.len() - 1]),
        Err(DecodeError::Malformed)
    );
    assert_eq!(images.decode(&last), Ok(5));
    assert_eq!(images.live_bytes, 128 << 20);
    for bytes in [last.as_slice(), JPEG, PNG] {
        assert_eq!(images.decode(bytes), full);
    }
    assert!(images.get(6).is_none());
    assert_eq!(&images.get(0).unwrap().rgba[..4], &[255, 0, 0, 255]);
    assert_eq!(&images.get(4).unwrap().rgba[..4], &[239, 106, 68, 255]);
}

#[test]
fn only_validated_dimensions_reach_preflight_and_refusal_precedes_expansion() {
    use super::Expansion;
    let mut images = Images::default();
    let over = red_corner(1206, 13267);
    assert_eq!(
        images.decode_if(&over, |_, _| panic!("invalid dimensions")),
        Err(DecodeError::Limit("pixels"))
    );

    // IHDR alone is valid for an estimate, but no image data follows.
    // A refusal must happen before the decoder looks for the next chunk.
    let header = &PNG[..33];
    assert_eq!(
        images.decode_if(header, |pixels, work| {
            assert_eq!(pixels, 120 * 60);
            assert_eq!(work, Expansion::PngFilteredBytes((120 * 3 + 1) * 60));
            false
        }),
        Err(DecodeError::Limit("decode work"))
    );
    assert_eq!(images.decode(header), Err(DecodeError::Malformed));
    assert_eq!(images.live_bytes, 0);
    assert_eq!(images.decode(PNG), Ok(0));
}

#[test]
fn packed_rgba_requires_exact_length_and_preserves_the_store_on_error() {
    let mut images = Images::default();
    assert_eq!(images.insert_rgba(0, 1, &[]), Err(DecodeError::Malformed));
    for size in [7, 9] {
        assert_eq!(
            images.insert_rgba(2, 1, &vec![0; size]),
            Err(DecodeError::Malformed)
        );
    }
    assert_eq!(
        images.insert_rgba(1, 16_385, &[]),
        Err(DecodeError::Limit("dimensions"))
    );
    assert_eq!(images.insert_rgba(1, 2, &[7; 8]), Ok(0));
    assert_eq!(images.get(0).unwrap().rgba, [7; 8]);
    assert_eq!(images.live_bytes, 8);
    images.live_bytes = super::MAX_LIVE - 3;
    assert_eq!(
        images.insert_rgba(1, 1, &[0; 4]),
        Err(DecodeError::Limit("document bytes"))
    );
    assert!(images.get(1).is_none());
}
