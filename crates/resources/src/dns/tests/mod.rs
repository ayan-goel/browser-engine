use super::{Error, Queries};
use crate::{Get, PinnedGet, RequestError, Url, UrlError};

const HOST: &[u8] = b"\x03www\x07example\x03org\0";
const OWNER: &[u8] = &[0xc0, 12];
const EDGE: &[u8] = b"\x04edge\xc0\x10";
const V4: &[u8] = &[1, 1, 1, 1];
const V6: &[u8] = &[0x26, 6, 0x47, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1];

fn plan() -> Get {
    Get::document(Url::parse("https://WWW.example.org:8443/path#part").unwrap()).unwrap()
}

fn queries() -> Queries {
    Queries::new(plan(), 0x1234, 0xabcd).unwrap()
}

// Independent wire fixtures keep a query encoding mistake from being echoed
// back as the expected response. Fixed IDs only identify synthetic packets.
fn reply(kind: u16) -> Vec<u8> {
    let id: u16 = if kind == 1 { 0x1234 } else { 0xabcd };
    let mut bytes = id.to_be_bytes().to_vec();
    bytes.extend([0x81, 0x80, 0, 1, 0, 0, 0, 0, 0, 0]);
    bytes.extend(HOST);
    bytes.extend(kind.to_be_bytes());
    bytes.extend([0, 1]);
    bytes
}

fn record(bytes: &mut Vec<u8>, owner: &[u8], kind: u16, data: &[u8]) {
    bytes[7] += 1;
    bytes.extend(owner);
    bytes.extend(kind.to_be_bytes());
    bytes.extend([0, 1, 0, 0, 0, 60]);
    bytes.extend(u16::try_from(data.len()).unwrap().to_be_bytes());
    bytes.extend(data);
}

fn direct(kind: u16, data: &[u8]) -> Vec<u8> {
    let mut bytes = reply(kind);
    record(&mut bytes, OWNER, kind, data);
    bytes
}

fn pin(a: &[u8], aaaa: &[u8]) -> Result<PinnedGet, Error> {
    queries().pin(a, aaaa)
}

#[test]
fn emit_only_in_questions_for_a_planned_name() {
    let queries = queries();
    for (kind, query) in [(1, queries.a()), (28, queries.aaaa())] {
        let mut expected = reply(kind);
        expected[2..4].copy_from_slice(&[1, 0]);
        assert_eq!(query, expected);
    }
    assert!(matches!(
        Queries::new(plan(), 7, 7),
        Err(Error::DuplicateId)
    ));
    for url in ["https://1.1.1.1/", "https://[2606:4700::1]/"] {
        let literal = Get::document(Url::parse(url).unwrap()).unwrap();
        assert!(matches!(Queries::new(literal, 1, 2), Err(Error::Literal)));
    }
}

#[test]
fn pin_only_after_both_families_complete() {
    let mut a = direct(1, V4);
    // DNS names compare without ASCII case and AA may vary by reply.
    a[13] = b'W';
    a[2] |= 0x04;
    record(&mut a, OWNER, 1, &[8, 8, 8, 8]);
    let aaaa = direct(28, V6);
    assert_eq!(pin(&a, &aaaa).unwrap().peer().to_string(), "1.1.1.1:8443");
    assert_eq!(
        pin(&a, &reply(28)).unwrap().peer().to_string(),
        "1.1.1.1:8443"
    );
    assert_eq!(
        pin(&reply(1), &aaaa).unwrap().peer().to_string(),
        "[2606:4700::1]:8443"
    );
    assert_eq!(
        pin(&reply(1), &reply(28)).unwrap_err(),
        Error::Request(RequestError::NoAddresses)
    );
    for n in 0..a.len() {
        assert!(pin(&a[..n], &aaaa).is_err());
    }
    for n in 0..aaaa.len() {
        assert!(pin(&a, &aaaa[..n]).is_err());
    }
}

#[test]
fn reject_late_disallowed_addresses_in_either_family_and_after_redirect() {
    let mut a = direct(1, V4);
    let mut aaaa = direct(28, V6);
    let denied = Error::Request(RequestError::Url(UrlError::ForbiddenAddress));
    let next = pin(&a, &aaaa).unwrap().request().redirect("/next").unwrap();
    let redirected = || Queries::new(next.clone(), 10, 11).unwrap();
    assert_eq!(redirected().pin(&a, &aaaa).unwrap_err(), Error::Mismatch);
    record(&mut aaaa, OWNER, 28, &[0; 16]);
    assert_eq!(pin(&a, &aaaa).unwrap_err(), denied);
    record(&mut a, OWNER, 1, &[127, 0, 0, 1]);
    let mut empty = reply(28);
    a[..2].copy_from_slice(&10u16.to_be_bytes());
    empty[..2].copy_from_slice(&11u16.to_be_bytes());
    assert_eq!(redirected().pin(&a, &empty).unwrap_err(), denied);
}

#[test]
fn require_exact_matching_question_flags_framing_and_record_shape() {
    let a = direct(1, V4);
    let aaaa = direct(28, V6);
    assert!(pin(&aaaa, &a).is_err());
    let mut wrong_id = aaaa.clone();
    wrong_id[1] ^= 1;
    assert_eq!(pin(&a, &wrong_id).unwrap_err(), Error::Mismatch);
    let question_end = reply(1).len();
    // Toggle one field at a time, including every unsupported flag group,
    // the response code, section counts and both copies of type and class.
    for (index, mask) in [
        (0, 1),
        (2, 0x80),
        (2, 8),
        (2, 2),
        (2, 1),
        (3, 128),
        (3, 64),
        (3, 32),
        (3, 16),
        (3, 3),
        (5, 1),
        (5, 3),
        (7, 1),
        (9, 1),
        (11, 1),
        (13, 1),
        (question_end - 3, 29),
        (question_end - 1, 1),
        (question_end + 3, 29),
        (question_end + 5, 2),
        (question_end + 11, 1),
    ] {
        let mut bad = a.clone();
        bad[index] ^= mask;
        assert!(pin(&bad, &aaaa).is_err(), "byte {index}, mask {mask}");
    }
    let mut extra = a.clone();
    extra.push(0);
    assert!(pin(&extra, &aaaa).is_err());
    assert!(pin(&direct(1, V6), &aaaa).is_err());
    assert!(pin(&a, &direct(28, V4)).is_err());
}

mod aliases;
mod limits;
mod special;
