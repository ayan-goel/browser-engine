use super::contract::{Contract, TOTAL};
use super::wire::Id;
use super::*;
use resources::Subresource::{Image, Style};
use resources::Url;
use std::io::Cursor;

const SHEET: Id = Id {
    contract: Contract::Fixture,
    tab: 7,
    document: 11,
    sequence: 2,
};
const BASE: &str = "https://fixture.test/start";

fn frame(url: &[u8]) -> Vec<u8> {
    // Hand-encode the peer reply so the writer cannot mask a decoder error.
    let mut bytes = b"BR\x02\x85".to_vec();
    for number in [7u64, 11, 2] {
        bytes.extend(number.to_le_bytes());
    }
    bytes.extend(((url.len() + 3) as u32).to_le_bytes());
    bytes.extend((url.len() as u16).to_le_bytes());
    bytes.extend(url);
    bytes.push(42);
    bytes
}

fn read(input: impl std::io::Read) -> Result<Delivery, Error> {
    let initial = Url::parse(BASE).unwrap();
    SHEET.read_reply(input, Some(Style), TOTAL, initial.origin())
}

#[test]
fn malformed_or_cross_origin_base_never_releases_a_body() {
    for url in [
        "",
        "/other",
        "http://fixture.test/",
        "https://other.test/",
        "https://fixture.test:444/",
        "https://FIXTURE.test/",
        "https://fixture.test:443/",
        "https://fixture.test/a/../b",
        "https://fixture.test/?",
        "https://fixture.test/#x",
        "https://user@fixture.test/",
        "https://fixture.test/%zz",
    ] {
        let mut input = Cursor::new(frame(url.as_bytes()));
        assert_eq!(read(&mut input).err(), Some(Error::Malformed));
        assert!(input.position() < input.get_ref().len() as u64);
    }
    assert_eq!(read(&frame(&[0xff])[..]).err(), Some(Error::Malformed));
}

#[test]
fn redirect_receipt_exposes_exact_generation_role_and_final_url() {
    let url = "https://fixture.test/final/style.css";
    let bytes = frame(url.as_bytes());
    let result = read(&bytes[..]).unwrap();
    assert_eq!((result.tab, result.document, result.sequence), (7, 11, 2));
    assert_eq!(result.role, Some(Style));
    assert_eq!(result.final_url.as_str(), url);
    assert_eq!(result.media, MediaType::Css);
    assert_eq!(result.body, [42]);
    for index in [4, 12, 20] {
        let mut wrong = bytes.clone();
        wrong[index] ^= 1;
        assert_eq!(read(&wrong[..]).err(), Some(Error::Stale));
    }
    let mut mixed = bytes.clone();
    mixed[3] = 0x86;
    assert_eq!(read(&mixed[..]).err(), Some(Error::Malformed));
    let other = Url::parse("https://other.test/").unwrap();
    assert_eq!(
        SHEET
            .read_reply(&bytes[..], Some(Style), TOTAL, other.origin())
            .err(),
        Some(Error::Malformed)
    );
    let mut v1 = bytes;
    v1[2] = 1;
    assert_eq!(read(&v1[..]).err(), Some(Error::Malformed));
}

#[test]
fn failure_cannot_cross_roles_or_versions() {
    let mut bytes = Vec::new();
    SHEET
        .write_reply(&mut bytes, Some(Image), Err(Error::Timeout))
        .unwrap();
    assert_eq!(read(&bytes[..]).err(), Some(Error::Malformed));
    bytes[2] = 1;
    assert_eq!(read(&bytes[..]).err(), Some(Error::Malformed));
}

#[test]
fn url_length_and_status_are_bounded_independently_of_the_body() {
    for len in [8191, 8192, 8193] {
        let url = format!("{BASE}{}", "x".repeat(len - BASE.len()));
        assert_eq!(read(&frame(url.as_bytes())[..]).is_ok(), len <= 8192);
    }
    let mut invalid = frame(BASE.as_bytes());
    invalid[32..34].copy_from_slice(&8192u16.to_le_bytes());
    assert_eq!(read(&invalid[..]).err(), Some(Error::Malformed));

    for (status, expected) in [
        (199u16, Error::Malformed),
        (200, Error::Malformed),
        (201, Error::HttpStatus(201)),
        (308, Error::Malformed),
        (404, Error::Missing),
        (599, Error::HttpStatus(599)),
        (600, Error::Malformed),
    ] {
        let mut bytes = SHEET.header(0x8a, 2).to_vec();
        bytes.extend(status.to_le_bytes());
        assert_eq!(read(&bytes[..]).err(), Some(expected));
    }
}

#[test]
fn preflight_denial_precedes_launch_and_dispatch() {
    use std::path::Path;
    use std::sync::atomic::AtomicBool;

    // A launch would fail with an I/O error instead of a policy refusal.
    let mut tab = Tab::new(7, Path::new("/nonexistent/controlled-broker")).unwrap();
    for (index, url) in [
        "https://fixture.test/start?q=private",
        "https://fixture.test:8443/",
        "https://other.test/",
        "fixture://reader/",
    ]
    .into_iter()
    .enumerate()
    {
        let doc = Id::first(Contract::Fixture, 7, 1 + index as u64).unwrap();
        assert_eq!(
            tab.navigate(doc.document, url, &AtomicBool::new(false))
                .err(),
            Some(Error::Denied)
        );
        let mut request = vec![];
        doc.write_request(&mut request, None, url).unwrap();
        let mut response = vec![];
        serve(7, doc.document, &request[..], &mut response, |_, _, _| {
            panic!("denied before dispatch")
        })
        .unwrap();
        let initial = Url::parse(BASE).unwrap();
        assert_eq!(
            doc.read_reply(&response[..], None, TOTAL, initial.origin())
                .err(),
            Some(Error::Denied)
        );
    }
}

#[test]
fn original_v1_fixture_frames_do_not_negotiate_a_downgrade() {
    let mut request = vec![];
    SHEET
        .write_request(&mut request, Some(Style), "color.css")
        .unwrap();
    request[2] = 1;
    assert_eq!(SHEET.read_request(&request[..]), Err(Error::Malformed));
    let mut reply = SHEET.header(5, 1).to_vec();
    reply[2] = 1;
    reply.push(0);
    assert_eq!(read(&reply[..]).err(), Some(Error::Malformed));
}
