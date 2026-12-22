use super::*;

const OTHER: &[u8] = b"\x03cdn\xc0\x10";

fn aliased(kind: u16, data: &[u8]) -> Vec<u8> {
    let mut bytes = reply(kind);
    let target = (bytes.len() + OWNER.len() + 10) as u8;
    record(&mut bytes, OWNER, 5, EDGE);
    record(&mut bytes, &[0xc0, target], kind, data);
    bytes
}

#[test]
fn alias_compression_preserves_the_https_authority() {
    let a = aliased(1, V4);
    let mut aaaa = reply(28);
    record(&mut aaaa, EDGE, 28, V6);
    record(&mut aaaa, OWNER, 5, b"\x04EdGe\xc0\x10");
    let pinned = pin(&a, &aaaa).unwrap();
    assert_eq!(pinned.peer().to_string(), "1.1.1.1:8443");
    assert_eq!(pinned.request().url().origin().host(), "www.example.org");
    assert_eq!(pinned.serialize(), b"GET /path HTTP/1.1\r\nHost: www.example.org:8443\r\nAccept-Encoding: identity\r\nConnection: close\r\n\r\n");
}

#[test]
fn every_answer_must_belong_to_one_identical_chain() {
    let a = aliased(1, V4);
    let aaaa = aliased(28, V6);
    assert!(pin(&a, &reply(28)).is_err());
    assert!(pin(&a, &direct(28, V6)).is_err());
    let mut divergent = reply(28);
    record(&mut divergent, OWNER, 5, OTHER);
    record(&mut divergent, OTHER, 5, EDGE);
    record(&mut divergent, EDGE, 28, V6);
    assert!(pin(&a, &divergent).is_err());

    for (owner, kind, data) in [
        (OWNER, 5, EDGE),
        (OWNER, 5, OTHER),
        (EDGE, 5, OWNER),
        (OTHER, 5, EDGE),
        (OTHER, 1, V4),
        (OWNER, 1, V4),
        (EDGE, 28, V6),
    ] {
        let mut mixed = a.clone();
        record(&mut mixed, owner, kind, data);
        assert!(pin(&mixed, &aaaa).is_err());
    }
    let mut wrong = reply(1);
    record(&mut wrong, EDGE, 1, V4);
    assert!(pin(&wrong, &direct(28, V6)).is_err());

    let mut incomplete = reply(1);
    record(&mut incomplete, OWNER, 5, EDGE);
    assert!(pin(&incomplete, &aaaa).is_err());
    let mut bad_length = a.clone();
    let len_at = reply(1).len() + 11;
    for len in [0, EDGE.len() - 1, EDGE.len() + 1] {
        bad_length[len_at] = len as u8;
        assert!(pin(&bad_length, &aaaa).is_err());
    }
}

#[test]
fn decoded_aliases_must_be_approved_dns_names() {
    for target in [
        b"\x03bad\x05local\0".as_slice(),
        b"\x03bad\x03org\x05onion\0",
        b"\x03a.b\xc0\x10",
        b"\x04bad-\xc0\x10",
        b"\x01a\0",
        b"\x011\x011\x011\x011\0",
        b"\x03a:b\xc0\x10",
    ] {
        let mut a = reply(1);
        let mut aaaa = reply(28);
        for (bytes, kind, data) in [(&mut a, 1, V4), (&mut aaaa, 28, V6)] {
            record(bytes, OWNER, 5, target);
            record(bytes, target, kind, data);
        }
        assert!(pin(&a, &aaaa).is_err());
    }
}

#[test]
fn pointers_must_reference_prior_name_boundaries() {
    for bad in [
        &[0xc0, 0][..],
        &[0xc0, 13],
        &[0xc0, 33],
        &[0xc0, 35],
        &[0xff, 0xff],
        &[1, b'x', 0xc0, 33],
        &[0x80, 12],
        &[0x40, 12],
    ] {
        let mut bytes = reply(1);
        record(&mut bytes, bad, 1, V4);
        assert!(pin(&bytes, &reply(28)).is_err());
    }
    // The last two address octets are a copy of the valid owner pointer.
    // Decoding it would give the right host from the wrong field.
    let mut a = direct(1, &[1, 1, 0xc0, 12]);
    let offset = a.len() as u8 - 2;
    record(&mut a, &[0xc0, offset], 1, V4);
    assert_eq!(pin(&a, &reply(28)).unwrap_err(), Error::InvalidName);
}
