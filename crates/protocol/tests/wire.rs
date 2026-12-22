use protocol::{Error, Failure, Frame, Operation, Reply, Request, TextRun};

fn operation() -> Operation {
    Operation::new(5, 6, 7).unwrap()
}

fn request(size: usize, width: u16) -> Request {
    Request {
        width,
        html: vec![b'a'; size],
    }
}

fn frame(text: &str) -> Reply {
    Reply::Frame(Frame {
        height: 32.,
        runs: vec![TextRun {
            x: -1.,
            y: 2.,
            width: 50.,
            height: 20.,
            text: text.into(),
        }],
    })
}

fn encode(reply: &Reply) -> Vec<u8> {
    let mut bytes = Vec::new();
    reply.write(&mut bytes, operation()).unwrap();
    bytes
}

#[test]
fn single_exchange_round_trips_and_rejects_wrong_direction() {
    let mut bytes = Vec::new();
    let req = request(3, 320);
    req.write(&mut bytes, operation()).unwrap();
    assert_eq!(Request::read(&bytes[..], operation()), Ok(req));
    assert_eq!(
        Reply::read(&bytes[..], operation()),
        Err(Error::Unauthorized)
    );
    for reply in [
        frame("café"),
        Reply::Failed(Failure::Document),
        Reply::Failed(Failure::Layout),
    ] {
        let bytes = encode(&reply);
        assert_eq!(Reply::read(&bytes[..], operation()), Ok(reply));
        assert_eq!(
            Request::read(&bytes[..], operation()),
            Err(Error::Unauthorized)
        );
    }
}

#[test]
fn stale_sender_and_invalid_headers_stop_before_payload() {
    let bytes = encode(&frame("text"));
    for index in [4, 12, 20] {
        let mut packet = bytes.clone();
        packet[index] ^= 1;
        assert_eq!(
            Reply::read(&packet[..32], operation()),
            Err(Error::Unauthorized)
        );
        assert_eq!(
            Request::read(&packet[..32], operation()),
            Err(Error::Unauthorized)
        );
    }
    for index in [0, 1, 2, 3] {
        let mut packet = bytes.clone();
        packet[index] = 255;
        assert!(Reply::read(&packet[..], operation()).is_err());
    }
    let mut oversized = bytes;
    oversized[28..32].copy_from_slice(&u32::MAX.to_le_bytes());
    assert_eq!(
        Reply::read(&oversized[..32], operation()),
        Err(Error::Limit)
    );
    for ids in [(0, 1, 2), (1, 0, 2), (1, 2, 0)] {
        assert!(Operation::new(ids.0, ids.1, ids.2).is_err());
    }
}

#[test]
fn no_partial_or_multiple_messages() {
    let mut bytes = encode(&frame("one"));
    for length in 0..bytes.len() {
        assert!(Reply::read(&bytes[..length], operation()).is_err());
    }
    bytes.extend_from_within(..);
    assert_eq!(Reply::read(&bytes[..], operation()), Err(Error::Malformed));
    let mut failure = encode(&Reply::Failed(Failure::Layout));
    failure[28] = 1;
    failure.push(0);
    assert!(Reply::read(&failure[..], operation()).is_err());
}

#[test]
fn invalid_geometry_utf8_and_record_lengths() {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1., 1048577.] {
        for index in [32, 56, 64] {
            let mut bytes = encode(&frame("a"));
            bytes[index..index + 8].copy_from_slice(&value.to_le_bytes());
            assert!(Reply::read(&bytes[..], operation()).is_err());
        }
    }
    for index in [72, 73, 74] {
        let mut bytes = encode(&frame("a"));
        bytes[index] = 255;
        assert_eq!(Reply::read(&bytes[..], operation()), Err(Error::Malformed));
    }
}

#[test]
fn html_and_width_limits_apply_in_both_directions() {
    for size in [0, 16383, 16384] {
        for width in [1, 4095, 4096] {
            let req = request(size, width);
            let mut bytes = Vec::new();
            req.write(&mut bytes, operation()).unwrap();
            assert_eq!(Request::read(&bytes[..], operation()), Ok(req));
            for bad in [0u16, 4097] {
                bytes[32..34].copy_from_slice(&bad.to_le_bytes());
                assert_eq!(Request::read(&bytes[..], operation()), Err(Error::Limit));
            }
            bytes[28..32].copy_from_slice(&16387u32.to_le_bytes());
            assert_eq!(Request::read(&bytes[..32], operation()), Err(Error::Limit));
        }
    }
    for req in [request(16385, 1), request(1, 4097), request(1, 0)] {
        let mut bytes = Vec::new();
        assert_eq!(req.write(&mut bytes, operation()), Err(Error::Limit));
        assert!(bytes.is_empty());
    }
}

#[test]
fn frame_limits_precede_any_write() {
    // The frame height and one run consume 42 bytes before the first text byte.
    for size in [65535, 65536] {
        let reply = frame(&"a".repeat(size - 42));
        let mut bytes = encode(&reply);
        assert_eq!(bytes.len(), 32 + size);
        for x in [-1048576.0_f64, 1048575., 1048576.] {
            bytes[40..48].copy_from_slice(&x.to_le_bytes());
            assert!(Reply::read(&bytes[..], operation()).is_ok());
        }
    }
    let mut bytes = Vec::new();
    assert_eq!(
        frame(&"a".repeat(65537 - 42)).write(&mut bytes, operation()),
        Err(Error::Limit)
    );
    assert!(bytes.is_empty());
}

#[test]
fn fixed_v1_request_has_independent_little_endian_fields() {
    let mut packet = [
        b'B', b'E', 1, 1, 5, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0, 7, 0, 0, 0, 0, 0, 0, 0,
        3, 0, 0, 0, 64, 1, b'a',
    ];
    assert_eq!(Request::read(&packet[..], operation()), Ok(request(1, 320)));
    for index in [4, 12, 20] {
        packet[index] ^= 1;
        assert_eq!(
            Request::read(&packet[..32], operation()),
            Err(Error::Unauthorized)
        );
        packet[index] ^= 1;
    }
    for length in 0..packet.len() {
        assert!(Request::read(&packet[..length], operation()).is_err());
    }
}
