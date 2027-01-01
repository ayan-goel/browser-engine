use protocol::{Discovery, DiscoveryTab, Error, Operation, Phase, RasterRequest, Resource};
use std::path::Path;

fn scan(html: &str, phase: Phase) -> Result<Vec<String>, Error> {
    let mut tab = DiscoveryTab::new(3, Path::new(env!("CARGO_BIN_EXE_fixture-worker")))?;
    let id = Operation::new(3, 5, 7)?;
    let mut request = RasterRequest {
        width: 320,
        height: 240,
        html: html.as_bytes().to_vec(),
        resources: Default::default(),
    };
    if phase == Phase::Images {
        request.resources.insert(
            "site.css".into(),
            Resource::Sheet(".gone { display: none }".into()),
        );
    }
    tab.start(id, Discovery { request, phase })?;
    tab.finish(id)?;
    Ok(tab.frame().unwrap().names.clone())
}

#[test]
fn stylesheet_eligibility_precedes_image_visibility() {
    let html = r#"<link rel=stylesheet href=site.css>
        <link disabled rel=stylesheet href="disabled.css">
        <link rel="alternate stylesheet" href=alt.css>
        <link rel=stylesheet href="https://other.test/leak.css">
        <img src=a.png><img src=a.png><img hidden src=b.png>
        <p class=gone><img src=hidden.gif></p><img src="file:///image.jpg">
        <img src="../outside.png"><img src="//outside.test/foo.png">
        <img src="sub/c.jpg"><script>fetch('bad')</script>"#;
    assert_eq!(scan(html, Phase::Sheets).unwrap(), ["site.css"]);
    assert_eq!(scan(html, Phase::Images).unwrap(), ["a.png", "sub/c.jpg"]);
}

#[test]
fn reject_unsupported_policy_and_excessive_reference_counts() {
    for html in [
        "<base href=https://elsewhere.test/>",
        "<meta http-equiv=Content-Security-Policy content=x>",
    ] {
        assert!(scan(html, Phase::Sheets).is_err());
        assert!(scan(html, Phase::Images).is_err());
    }
    let mut source = (0..64)
        .map(|i| format!("<img src='{i}.png'>"))
        .collect::<String>();
    assert_eq!(scan(&source, Phase::Images).unwrap().len(), 64);
    // Surplus pictures are left out in document order. Surplus sheets are not.
    source.push_str("<img src=excess.png><img src=0.png>");
    let names = scan(&source, Phase::Images).unwrap();
    assert!(names.len() == 64 && names[63] == "63.png");
    let sheets = (0..65)
        .map(|i| format!("<link rel=stylesheet href='{i}.css'>"))
        .collect::<String>();
    assert!(scan(&sheets, Phase::Sheets).is_err());
}

#[test]
fn reply_authority_is_bound_to_identity_phase_and_complete_packet() {
    use protocol::References;
    let id = Operation::new(1, 2, 3).unwrap();
    let mut names = References::default();
    names
        .add(protocol::Grammar::Fixture, "./sheet.css")
        .unwrap();
    assert!(
        names
            .add(protocol::Grammar::Fixture, "./sheet.css")
            .is_err()
    );
    assert!(
        names
            .add(
                protocol::Grammar::Fixture,
                "https://elsewhere.test/style.css"
            )
            .is_err()
    );
    assert!(
        names
            .add(protocol::Grammar::Fixture, &"a".repeat(257))
            .is_err()
    );
    let mut bytes = Vec::new();
    names.write(&mut bytes, id, Phase::Sheets).unwrap();
    let read = |raw: &[u8]| References::read(raw, id, Phase::Sheets);
    assert_eq!(read(&bytes), Ok(names));
    for end in 0..bytes.len() {
        assert!(read(&bytes[..end]).is_err());
    }
    assert_eq!(
        References::read(bytes.as_slice(), id, Phase::Images),
        Err(Error::Unauthorized)
    );
    assert_eq!(
        References::read(
            bytes.as_slice(),
            Operation::new(1, 2, 4).unwrap(),
            Phase::Sheets
        ),
        Err(Error::Unauthorized)
    );
    bytes.push(1);
    assert!(read(&bytes).is_err());
    bytes[28..32].copy_from_slice(&u32::MAX.to_le_bytes());
    assert_eq!(read(&bytes), Err(Error::Limit));
}

#[test]
fn encoded_discovery_validates_the_role_before_emitting_any_bytes() {
    let id = Operation::new(2, 1, 2).unwrap();
    let mut packet = Discovery {
        phase: Phase::Images,
        request: RasterRequest {
            width: 320,
            height: 240,
            html: b"<p>doc".to_vec(),
            resources: [("guide.css".into(), Resource::Sheet("p{color:red}".into()))].into(),
        },
    };
    let mut bytes = Vec::new();
    packet.write(&mut bytes, id).unwrap();
    let decoded = Discovery::read(bytes.as_slice(), id, Phase::Images).unwrap();
    assert_eq!(decoded.request, packet.request);
    bytes.clear();
    packet.phase = Phase::Sheets;
    assert_eq!(packet.write(&mut bytes, id), Err(Error::Unauthorized));
    assert!(bytes.is_empty());
}

#[test]
fn a_sheet_that_is_not_the_described_one_never_applies() {
    let html = "<link rel=StyleSheet href=site.css INTEGRITY='sha256-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA='>
                <link rel=stylesheet href=unavailable.css integrity=sha512-AAAA>
                <link rel=stylesheet href=ordinary.css integrity='  '>
                <img class=gone src=kept.png>";
    // The second can match nothing, since its digest is too short.
    assert_eq!(
        scan(html, Phase::Sheets).unwrap(),
        ["site.css", "ordinary.css"]
    );
    // Even a caller supplying site.css cannot use its display:none rule.
    assert_eq!(scan(html, Phase::Images).unwrap(), ["kept.png"]);
    let shared = "<link rel=stylesheet href=site.css integrity=sha384-AAAA>
                  <link rel=stylesheet href=site.css>
                  <img class=gone src=hidden.png>";
    assert_eq!(scan(shared, Phase::Sheets).unwrap(), ["site.css"]);
    assert!(scan(shared, Phase::Images).unwrap().is_empty());
}

#[test]
fn an_unsupported_declaration_refuses_both_scans_even_after_a_link() {
    for tag in [
        "<MeTa charset=windows-1252>",
        "<meta hidden charset='UTF-16LE'>",
        "<meta charset>",
        "<meta http-equiv=Content-Security-Policy content=none>",
        "<base href='/other/'>",
    ] {
        let source = format!("<link rel=stylesheet href=site.css><img src=p>{tag}");
        for phase in [Phase::Sheets, Phase::Images] {
            assert!(scan(&source, phase).is_err(), "{tag}");
        }
    }
    for label in ["utf-8", "UTF8", " uTf-8 "] {
        let source = format!("<meta charset='{label}'><link rel=stylesheet href=site.css>");
        assert_eq!(scan(&source, Phase::Sheets).unwrap(), ["site.css"]);
    }
}
