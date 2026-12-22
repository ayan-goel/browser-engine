use protocol::{
    Error, Failure, HitRegion, Operation, RasterFrame, RasterRequest, Request, Resource,
};
use std::collections::BTreeMap;

fn id() -> Operation {
    Operation::new(1, 2, 3).unwrap()
}

fn request() -> RasterRequest {
    RasterRequest {
        width: 1,
        height: 2,
        html: vec![255],
        resources: BTreeMap::from([
            ("a".into(), Resource::Sheet("x".into())),
            ("b".into(), Resource::Image(vec![255])),
        ]),
    }
}

fn frame() -> RasterFrame {
    RasterFrame {
        width: 1,
        height: 2,
        rgba: vec![255; 8],
        hits: vec![HitRegion {
            left: 0,
            top: 0,
            right: 1,
            bottom: 2,
            target: Some("a#b".into()),
        }],
    }
}

fn read(bytes: &[u8]) -> Result<RasterFrame, Error> {
    RasterFrame::read(bytes, id(), 1, 2)
}

#[test]
fn messages_require_v2_exact_authority_direction_and_eof() {
    let mut input = vec![];
    request().write(&mut input, id()).unwrap();
    assert_eq!(&input[..4], b"BE\x02\x01");
    assert_eq!(RasterRequest::read(&input[..], id()), Ok(request()));
    assert!(Request::read(&input[..], id()).is_err());
    assert_eq!(read(&input), Err(Error::Unauthorized));
    let mut output = vec![];
    frame().write(&mut output, id()).unwrap();
    assert_eq!(read(&output), Ok(frame()));
    assert_eq!(
        RasterRequest::read(&output[..], id()),
        Err(Error::Unauthorized)
    );
    for mut packet in [input, output] {
        let rejected = |bytes: &[u8]| {
            assert!(RasterRequest::read(bytes, id()).is_err());
            assert!(read(bytes).is_err());
        };
        for n in 0..packet.len() {
            rejected(&packet[..n]);
        }
        for offset in [0, 1, 2, 3, 4, 12, 20, 31] {
            packet[offset] ^= 255;
            rejected(&packet);
            packet[offset] ^= 255;
        }
        packet.push(0);
        rejected(&packet);
    }
}

#[test]
fn resource_records_cannot_alias_or_change_role() {
    let mut bytes = vec![];
    request().write(&mut bytes, id()).unwrap();
    // Six viewport/length bytes and one HTML byte precede two nine-byte records.
    assert_eq!(&bytes[39..48], &[1, 1, 0, 1, 0, 0, 0, b'a', b'x']);
    for (offset, value) in [(39, 3), (40, 0), (42, 255), (46, 0), (47, 255), (55, b'a')] {
        let mut bad = bytes.clone();
        bad[offset] = value;
        assert!(RasterRequest::read(&bad[..], id()).is_err());
    }
    for bad in ["", "../a", "//host", "a#b", "a:b", "a\\b", "a\n", "a%00"] {
        let mut req = request();
        req.resources
            .insert(bad.into(), Resource::Sheet(String::new()));
        let mut packet = vec![];
        assert!(req.write(&mut packet, id()).is_err());
        assert!(packet.is_empty());
    }
}

#[test]
fn viewport_html_resource_and_packet_budgets_are_inclusive() {
    let mut req = request();
    for n in [2047, 2048, 2049] {
        req.width = n;
        req.height = n;
        assert_eq!(req.write(vec![], id()).is_ok(), n <= 2048);
    }
    req.height = 1;
    req.width = 0;
    assert_eq!(req.write(vec![], id()), Err(Error::Limit));
    req.width = 1;
    for size in [16383, 16384, 16385] {
        req.html = vec![0; size];
        assert_eq!(req.write(vec![], id()).is_ok(), size <= 16384);
    }
    req.html.clear();
    req.resources.clear();
    for n in 1..=65 {
        req.resources.insert(n.to_string(), Resource::Image(vec![]));
        assert_eq!(req.write(vec![], id()).is_ok(), n <= 64);
    }
    for n in [255, 256, 257] {
        req.resources = BTreeMap::from([("a".repeat(n), Resource::Image(vec![]))]);
        assert_eq!(req.write(vec![], id()).is_ok(), n <= 256);
    }
    for n in [1048575, 1048576, 1048577] {
        req.resources = BTreeMap::from([("a".into(), Resource::Image(vec![0; n - 14]))]);
        let mut bytes = vec![];
        if n <= 1048576 {
            req.write(&mut bytes, id()).unwrap();
            assert_eq!(RasterRequest::read(&bytes[..], id()).unwrap(), req);
        } else {
            assert_eq!(req.write(&mut bytes, id()), Err(Error::Limit));
            assert!(bytes.is_empty());
        }
    }
}

#[test]
fn require_expected_dimensions_opaque_pixels_and_safe_nonempty_regions() {
    let mut bytes = vec![];
    frame().write(&mut bytes, id()).unwrap();
    assert!(RasterFrame::read(&bytes[..], id(), 2, 1).is_err());
    for (offset, byte) in [
        (32, 0),
        (39, 254),
        (44, 1),
        (46, 2),
        (48, 2),
        (50, 3),
        (52, 4),
        (54, b':'),
    ] {
        let mut bad = bytes.clone();
        bad[offset] = byte;
        assert!(read(&bad).is_err(), "offset {offset}");
    }
    let mut reply = frame();
    reply.rgba.pop();
    let mut output = vec![];
    assert!(reply.write(&mut output, id()).is_err());
    assert!(output.is_empty());
    for failure in [Failure::Document, Failure::Layout] {
        let mut bytes = vec![];
        RasterFrame::write_failure(&mut bytes, id(), &failure).unwrap();
        assert_eq!(read(&bytes), Err(Error::Rejected(failure)));
        bytes[28] = 1;
        bytes.push(1);
        assert!(read(&bytes).is_err());
    }
}

#[test]
fn hit_testing_honors_occlusion_and_half_open_edges() {
    let mut reply = frame();
    reply.hits.push(HitRegion {
        left: 0,
        top: 1,
        right: 1,
        bottom: 2,
        target: None,
    });
    let mut bytes = vec![];
    reply.write(&mut bytes, id()).unwrap();
    let reply = read(&bytes).unwrap();
    assert_eq!(reply.hit_test(0, 0), Some("a#b"));
    assert_eq!(reply.hit_test(0, 1), None);
    assert_eq!(reply.hit_test(1, 0), None);
}

#[test]
fn hit_count_text_and_total_size_have_independent_caps() {
    let mut reply = frame();
    for n in [255, 256, 257] {
        reply.hits[0].target = Some("a".repeat(n));
        assert_eq!(reply.write(vec![], id()).is_ok(), n <= 256);
    }
    // 1,024 records of ten fixed bytes plus 54 target bytes fill 64 KiB.
    reply.hits[0].target = Some("a".repeat(54));
    for count in [1023, 1024, 1025] {
        reply.hits.resize(count, reply.hits[0].clone());
        reply.hits.last_mut().unwrap().target = None;
        assert_eq!(reply.write(vec![], id()).is_ok(), count <= 1024);
        reply.hits.last_mut().unwrap().target = Some("a".repeat(54));
    }
    reply.hits.pop();
    for size in [53, 54, 55] {
        reply.hits[0].target = Some("a".repeat(size));
        assert_eq!(reply.write(vec![], id()).is_ok(), size <= 54);
    }
}

#[test]
fn forged_lengths_are_rejected_independently_of_the_writer() {
    let mut bytes = vec![];
    frame().write(&mut bytes, id()).unwrap();
    bytes[28..32].copy_from_slice(&(12u32 + 65537).to_le_bytes());
    assert_eq!(read(&bytes[..32]), Err(Error::Limit));
    bytes.truncate(44);
    // Each extra blocker costs only ten bytes, so this passes the byte budget.
    for _ in 0..1025 {
        bytes.extend_from_slice(&[0, 0, 0, 0, 1, 0, 1, 0, 0, 0]);
    }
    bytes[28..32].copy_from_slice(&(12u32 + 10250).to_le_bytes());
    assert_eq!(read(&bytes), Err(Error::Limit));
    let mut bytes = vec![];
    request().write(&mut bytes, id()).unwrap();
    bytes[28..32].copy_from_slice(&1048577u32.to_le_bytes());
    assert_eq!(RasterRequest::read(&bytes[..32], id()), Err(Error::Limit));
    bytes[28..32].copy_from_slice(&25u32.to_le_bytes());
    bytes[36..38].copy_from_slice(&16385u16.to_le_bytes());
    assert_eq!(RasterRequest::read(&bytes[..], id()), Err(Error::Limit));
}
