use super::contract::TOTAL;
use super::reply::Content;
use super::wire::*;
use super::*;
use resources::Subresource::{Image, Style};
use std::io::Cursor;

const DOC: Id = Id {
    contract: Contract::Fixture,
    tab: 12,
    document: 14,
    sequence: 1,
};
const CSS: Id = Id { sequence: 2, ..DOC };

fn initial() -> Url {
    Url::parse("https://fixture.test/start").unwrap()
}

#[test]
fn identity_role_and_size_precede_payload_reads() {
    for index in [0, 2, 3, 4, 12, 20, 31] {
        let mut bytes = Vec::new();
        CSS.write_request(&mut bytes, Some(Style), "path").unwrap();
        bytes[index] ^= 0xff;
        let mut input = Cursor::new(bytes);
        assert!(CSS.read_request(&mut input).is_err());
        assert_eq!(input.position(), 32);

        let mut bytes = Vec::new();
        CSS.write_reply(
            &mut bytes,
            Some(Style),
            Ok(Content {
                style_blocks: 0,
                url: initial(),
                media: MediaType::Css,
                body: vec![9],
            }),
        )
        .unwrap();
        bytes[index] ^= 0xff;
        let mut input = Cursor::new(bytes);
        assert!(
            CSS.read_reply(&mut input, Some(Style), TOTAL, initial().origin())
                .is_err()
        );
        assert_eq!(input.position(), 32);
    }
}

#[test]
fn receiver_refuses_stale_wrong_media_and_truncated_replies() {
    let mut bytes = Vec::new();
    CSS.write_reply(
        &mut bytes,
        Some(Style),
        Ok(Content {
            style_blocks: 0,
            url: initial(),
            media: MediaType::Css,
            body: vec![0],
        }),
    )
    .unwrap();
    // Replay an old reply on an actual pipe while a later sheet is due.
    // Role alone would authorize the same bytes for both requests.
    let (mut reader, mut writer) = std::io::pipe().unwrap();
    std::io::Write::write_all(&mut writer, &bytes).unwrap();
    drop(writer);
    assert!(matches!(
        CSS.next()
            .unwrap()
            .read_reply(&mut reader, Some(Style), TOTAL, initial().origin()),
        Err(Error::Stale)
    ));
    assert!(matches!(
        CSS.read_reply(&bytes[..], Some(Image), TOTAL, initial().origin()),
        Err(Error::Malformed)
    ));
    for end in 0..bytes.len() {
        assert!(
            CSS.read_reply(&bytes[..end], Some(Style), TOTAL, initial().origin())
                .is_err()
        );
    }
    assert!(matches!(
        CSS.read_reply(&bytes[..], Some(Style), 0, initial().origin()),
        Err(Error::Limit)
    ));
    assert!(
        CSS.read_reply(&bytes[..], Some(Style), 1, initial().origin())
            .is_ok()
    );
    let mut failure = Vec::new();
    CSS.write_reply(&mut failure, Some(Image), Err(Error::Missing))
        .unwrap();
    failure[28] = 1;
    assert!(matches!(
        CSS.read_reply(&failure[..], Some(Image), TOTAL, initial().origin()),
        Err(Error::Malformed)
    ));
}

#[test]
fn request_body_and_attempt_ceilings_are_inclusive() {
    assert!(Id::first(Contract::Fixture, 0, 1).is_err());
    assert!(Id::first(Contract::Fixture, 1, 0).is_err());
    assert!(DOC.write_request(Vec::new(), Some(Image), "x").is_err());
    assert!(CSS.write_request(Vec::new(), None, "x").is_err());
    for (id, role, limit) in [(DOC, None, 8192), (CSS, Some(Style), 256)] {
        for n in [limit - 1, limit, limit + 1] {
            let mut bytes = Vec::new();
            assert_eq!(
                id.write_request(&mut bytes, role, &"x".repeat(n)).is_ok(),
                n <= limit
            );
            if n <= limit {
                assert_eq!(id.read_request(&bytes[..]).unwrap().1.len(), n);
            }
        }
    }
    for (media, cap) in [
        (MediaType::Html, 16384),
        (MediaType::Css, 65536),
        (MediaType::Gif, TOTAL),
    ] {
        for size in [cap - 1, cap, cap + 1] {
            assert_eq!(
                Contract::Fixture.check_body(media, size, TOTAL).is_ok(),
                size <= cap
            );
        }
    }
    for sequence in [128, 129, 130] {
        let previous = Id {
            sequence: sequence - 1,
            ..DOC
        };
        assert_eq!(previous.next().is_ok(), sequence <= 129);
    }
}

#[test]
fn service_rejects_wrong_launch_ids_and_roles_without_dispatch() {
    for id in [Id { tab: 13, ..DOC }, Id { document: 1, ..DOC }, CSS] {
        let mut input = vec![];
        let kind = (id.sequence != 1).then_some(Style);
        id.write_request(&mut input, kind, "https://fixture.test/color.html")
            .unwrap();
        let mut output = vec![];
        assert_eq!(
            serve(12, 14, &input[..], &mut output, |_, _, _| panic!(
                "unexpected dispatch"
            )),
            Err(Error::Stale)
        );
        assert!(output.is_empty());
    }
}

#[test]
fn expired_and_stopped_operations_discard_buffered_success() {
    use std::sync::atomic::AtomicBool;
    use std::time::{Duration, Instant};

    for (stopped, delay, expected) in [(true, 5, Error::Cancelled), (false, 0, Error::Timeout)] {
        // Buffer and decode a real receipt before the final decision.
        // Force expiry or stop without depending on scheduler timing.
        let (reader, writer) = std::io::pipe().unwrap();
        DOC.write_reply(
            writer,
            None,
            Ok(Content {
                style_blocks: 0,
                url: initial(),
                media: MediaType::Html,
                body: vec![1],
            }),
        )
        .unwrap();
        let reply = DOC
            .read_reply(reader, None, TOTAL, initial().origin())
            .unwrap();
        let stop = AtomicBool::new(stopped);
        let mut budget = Budget::new(&stop);
        budget.deadline = Instant::now() + Duration::from_secs(delay);
        assert_eq!(budget.accept(Ok(reply)).err(), Some(expected));
    }
}

#[test]
fn search_permission_is_explicit_and_only_for_public_html() {
    let id = Id {
        contract: Contract::Public,
        ..DOC
    };
    for bits in [0, 1, 2, 3, 64, 65, 66, 67, 4, 68, 255] {
        let mut bytes = vec![];
        let result = id.write_reply(
            &mut bytes,
            None,
            Ok(Content {
                style_blocks: bits,
                url: initial(),
                media: MediaType::Html,
                body: b"<form>".to_vec(),
            }),
        );
        if bits & !0x43 != 0 {
            assert!(result.is_err());
            continue;
        }
        result.unwrap();
        let (_, decoded) = id
            .read_receipt(&bytes[..], None, TOTAL, initial().origin())
            .unwrap();
        assert_eq!(bits, decoded);
        assert!(
            DOC.read_receipt(&bytes[..], None, TOTAL, initial().origin())
                .is_err()
        );
    }
}
