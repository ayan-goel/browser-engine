//! Both directions of the script worker's pipe, and what they refuse.
use protocol::{Error, Operation, ScriptReply, ScriptRequest};
use resources::{MediaType, Subresource};

fn id() -> Operation {
    Operation::new(1, 2, 3).unwrap()
}

fn request() -> ScriptRequest {
    let need = |kind, name: &str| (kind, name.to_owned());
    ScriptRequest {
        address: "https://a.test/?q".into(),
        width: 800,
        height: 600,
        opened: 1_798_775_000_123,
        inline: true,
        last: false,
        presses: vec![],
        html: b"<p>\xc3\xa9".to_vec(),
        files: vec![
            (
                need(Subresource::Script, "https://cdn.test/a.js"),
                Some((MediaType::Script, b"1".to_vec())),
            ),
            (need(Subresource::Code, "https://a.test/b.js"), None),
            (
                need(Subresource::Data, "https://a.test/c"),
                Some((MediaType::Json, b"{}".to_vec())),
            ),
        ],
    }
}

fn encoded() -> Vec<u8> {
    let mut bytes = vec![];
    request().write(&mut bytes, id()).unwrap();
    bytes
}

#[test]
fn a_request_survives_and_no_prefix_or_suffix_does() {
    let bytes = encoded();
    assert!(ScriptRequest::read(&bytes[..], id()).unwrap() == request());
    for end in 0..bytes.len() {
        assert!(ScriptRequest::read(&bytes[..end], id()).is_err(), "{end}");
    }
    let mut longer = bytes.clone();
    longer.push(0);
    assert!(ScriptRequest::read(&longer[..], id()).is_err());
    let other = Operation::new(1, 2, 4).unwrap();
    let wrong = ScriptRequest::read(&bytes[..], other).err();
    assert_eq!(wrong, Some(Error::Unauthorized));
}

#[test]
fn a_file_keeps_the_type_that_its_role_allows() {
    for (kind, media) in [
        (Subresource::Image, MediaType::Png),
        (Subresource::Script, MediaType::Png),
    ] {
        let mut bad = request();
        bad.files[0].0.0 = kind;
        bad.files[0].1 = Some((media, vec![]));
        assert_eq!(bad.write(vec![], id()), Err(Error::Unauthorized));
    }
    // The worker reads each type only where its role allows it.
    for (kind, media, fits) in [
        (Subresource::Style, MediaType::Css, true),
        (Subresource::Script, MediaType::Css, false),
        (Subresource::Script, MediaType::Json, false),
        (Subresource::Style, MediaType::Script, false),
        (Subresource::Data, MediaType::Css, false),
    ] {
        let mut crossed = request();
        crossed.files[0].0.0 = kind;
        crossed.files[0].1 = Some((media, vec![]));
        let mut bytes = vec![];
        crossed.write(&mut bytes, id()).unwrap();
        assert_eq!(ScriptRequest::read(&bytes[..], id()).is_ok(), fits);
    }
}

#[test]
fn replies_hold_a_document_or_names_that_the_broker_could_get() {
    let read = |reply: &ScriptReply| {
        let mut bytes = vec![];
        reply.write(&mut bytes, id()).unwrap();
        ScriptReply::read(&bytes[..], id())
    };
    let needs = |name: &str| ScriptReply::Needs(vec![(Subresource::Data, name.into())]);
    for good in [
        needs("https://a.test/x?y"),
        ScriptReply::Document("<p>é".into()),
        ScriptReply::Unchanged,
    ] {
        assert_eq!(read(&good).as_ref(), Ok(&good));
    }
    for bad in [
        needs("http://a.test/"),
        needs("/relative"),
        needs("https://a.test/#f"),
        needs("https://a.test/\n"),
        ScriptReply::Needs(vec![]),
        ScriptReply::Document(vec![0xff]),
    ] {
        assert_eq!(read(&bad), Err(Error::Malformed), "{bad:?}");
    }
    let large = ScriptReply::Document(vec![b' '; (2 << 20) + 1]);
    assert_eq!(large.write(vec![], id()), Err(Error::Limit));
}
