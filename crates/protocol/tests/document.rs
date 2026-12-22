use protocol::{DocumentLoad, Error, Operation, Phase, References};
use resources::{Delivery, MediaType, Subresource, Url};

fn worker() -> &'static std::path::Path {
    std::path::Path::new(env!("CARGO_BIN_EXE_fixture-worker"))
}

fn receipt(sequence: u64) -> Delivery {
    Delivery {
        tab: 5,
        document: 10,
        sequence,
        role: None,
        final_url: Url::parse("https://fixture.test/page").unwrap(),
        media: MediaType::Html,
        body: b"<p>document".to_vec(),
    }
}

fn load(doc: Delivery) -> Result<DocumentLoad, Error> {
    let initial = Url::parse("https://fixture.test/redirect#local").unwrap();
    DocumentLoad::start(5, 10, &initial, 320, 240, doc)
}

#[test]
fn document_receipt_must_belong_to_the_original_navigation() {
    for mutate in [
        (|d: &mut Delivery| d.tab += 1) as fn(&mut Delivery),
        |d| d.document -= 1,
        |d| d.sequence += 1,
        |d| d.role = Some(Subresource::Style),
        |d| d.media = MediaType::Css,
        |d| d.final_url = Url::parse("https://other.test/page").unwrap(),
        |d| d.final_url = Url::parse("https://fixture.test/page?").unwrap(),
        |d| d.final_url = Url::parse("https://fixture.test/page#").unwrap(),
    ] {
        let mut doc = receipt(1);
        mutate(&mut doc);
        assert!(matches!(load(doc), Err(Error::Unauthorized)));
    }
}

fn stylesheet(seq: u64) -> Delivery {
    Delivery {
        role: Some(Subresource::Style),
        media: MediaType::Css,
        body: b"p {color:red}".to_vec(),
        final_url: Url::parse("https://fixture.test/redirected.css").unwrap(),
        ..receipt(seq)
    }
}

#[test]
fn late_duplicate_and_wrong_role_cannot_advance_a_scan() {
    let mut page = load(receipt(1)).unwrap();
    let (id, _) = page.begin(Phase::Sheets).unwrap();
    assert_eq!(page.attach(stylesheet(2)), Err(Error::Unauthorized));
    page.accept(
        id,
        References {
            names: vec!["a.css".into(), "b.css".into()],
        },
    )
    .unwrap();
    for mutate in [
        (|d: &mut Delivery| d.tab += 1) as fn(&mut Delivery),
        |d| d.document -= 1,
        |d| d.sequence += 1,
        |d| d.role = Some(Subresource::Image),
        |d| d.final_url = Url::parse("https://other.test/a.css").unwrap(),
    ] {
        let mut bad = stylesheet(2);
        mutate(&mut bad);
        assert_eq!(page.attach(bad), Err(Error::Unauthorized));
        assert_eq!(page.next_name(), Some("a.css"));
    }
    page.attach(stylesheet(2)).unwrap();
    assert_eq!(page.attach(stylesheet(2)), Err(Error::Unauthorized));
    assert_eq!(page.next_name(), Some("b.css"));
    page.attach(stylesheet(3)).unwrap();
    let (id, input) = page.begin(Phase::Images).unwrap();
    assert_eq!(id.ids(), [5, 10, 2]);
    assert_eq!(input.request.resources.len(), 2);
    page.accept(
        id,
        References {
            names: vec!["missing.png".into()],
        },
    )
    .unwrap();
    let fourth = Operation::new(5, 10, 4).unwrap();
    assert_eq!(
        page.missing(fourth, Subresource::Style),
        Err(Error::Unauthorized)
    );
    page.missing(fourth, Subresource::Image).unwrap();
    let paint = page.paint(worker()).unwrap();

    // A resource redirect must never replace the committed document base.
    let expected = Operation::new(5, 10, 3).unwrap();
    let (url, frame) = paint.commit(expected).unwrap();
    assert_eq!(url.as_str(), "https://fixture.test/page");
    assert_eq!((frame.width, frame.height), (320, 240));
}

#[test]
fn superseding_navigation_cannot_publish_an_old_address() {
    let mut page = load(receipt(1)).unwrap();
    for phase in [Phase::Sheets, Phase::Images] {
        let (op, _) = page.begin(phase).unwrap();
        page.accept(op, References::default()).unwrap();
    }
    let paint = page.paint(worker()).unwrap();
    let current = Operation::new(5, 11, 3).unwrap();
    assert_eq!(paint.commit(current), Err(Error::Unauthorized));
}

#[test]
fn matching_foreign_addresses_and_incomplete_discovery_produce_no_page() {
    for url in [
        "https://other.test/page",
        "https://fixture.test:8443/page",
        "https://fixture.test/page?x",
        "fixture://reader/index.html",
    ] {
        let target = Url::parse(url).unwrap();
        let doc = Delivery {
            final_url: target.clone(),
            ..receipt(1)
        };
        assert!(matches!(
            DocumentLoad::start(5, 10, &target, 320, 240, doc),
            Err(Error::Unauthorized)
        ));
    }
    let mut page = load(receipt(1)).unwrap();
    assert!(page.begin(Phase::Images).is_err());
    let (id, _) = page.begin(Phase::Sheets).unwrap();
    page.accept(id, References::default()).unwrap();
    assert!(matches!(page.paint(worker()), Err(Error::Unauthorized)));
}

#[test]
fn child_rejection_cannot_publish_a_redirect() {
    let mut doc = receipt(1);
    doc.body = "<div>".repeat(257).into_bytes();
    let mut page = load(doc).unwrap();
    for phase in [Phase::Sheets, Phase::Images] {
        let (op, _) = page.begin(phase).unwrap();
        page.accept(op, References::default()).unwrap();
    }
    assert!(matches!(
        page.paint(worker()),
        Err(Error::Rejected(protocol::Failure::Document))
    ));
}

fn packet() -> (protocol::PendingFrame, Vec<u8>) {
    let mut page = load(receipt(1)).unwrap();
    for phase in [Phase::Sheets, Phase::Images] {
        let (op, _) = page.begin(phase).unwrap();
        page.accept(op, References::default()).unwrap();
    }
    let (pending, request) = page.raster().unwrap();
    let mut bytes = vec![];
    request.write(&mut bytes, pending.operation()).unwrap();
    (pending, bytes)
}

#[test]
fn only_a_complete_bound_raster_can_release_the_final_url() {
    let (pending, bytes) = packet();
    let id = Operation::new(5, 10, 3).unwrap();
    let mut output = Vec::new();
    protocol::render::serve(
        protocol::render::Mode::Raster,
        id,
        bytes.as_slice(),
        &mut output,
    )
    .unwrap();
    let ready = pending.read(&output).unwrap();
    let (url, frame) = ready.commit(id).unwrap();
    assert_eq!(url.as_str(), "https://fixture.test/page");
    assert_eq!(frame.rgba.len(), 320 * 240 * 4);
    for offset in [0, 2, 3, 4, 12, 20, 28, 32, 34, 39] {
        let mut changed = output.clone();
        changed[offset] ^= 1;
        assert!(packet().0.read(&changed).is_err());
    }
    assert!(packet().0.read(&output[..output.len() - 1]).is_err());
    output.push(0);
    assert!(packet().0.read(&output).is_err());
}
