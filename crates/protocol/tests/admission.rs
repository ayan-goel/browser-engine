use protocol::{Assembly, Error, Operation, Phase, References};
use resources::MediaType;

fn id(n: u64) -> Operation {
    Operation::new(5, 1, n).unwrap()
}
fn page() -> Assembly {
    Assembly::new(5, 1, 320, 240, b"<p>test".to_vec()).unwrap()
}
fn names(items: &[&str]) -> References {
    References {
        names: items.iter().map(|name| name.to_string()).collect(),
    }
}

#[test]
fn admissions_are_tied_to_the_matching_scan_and_role() {
    let mut p = page();
    assert!(p.begin(Phase::Images).is_err());
    let (op, _) = p.begin(Phase::Sheets).unwrap();
    assert!(p.begin(Phase::Sheets).is_err());
    assert_eq!(op, id(1));
    assert_eq!(
        p.accept(id(2), names(&["safe.css"])),
        Err(Error::Unauthorized)
    );
    p.accept(op, names(&["safe.css"])).unwrap();
    assert_eq!(p.next_name(), Some("safe.css"));
    assert!(p.attach("new.css", MediaType::Css, Vec::new()).is_err());
    assert!(p.attach("safe.css", MediaType::Png, Vec::new()).is_err());
    assert!(p.attach("safe.css", MediaType::Css, vec![0xff]).is_err());
    p.attach("safe.css", MediaType::Css, b"p{color:red}".to_vec())
        .unwrap();
    assert!(p.attach("safe.css", MediaType::Css, Vec::new()).is_err());
    let (image_op, scan) = p.begin(Phase::Images).unwrap();
    assert_eq!(scan.request.resources.len(), 1);
    assert_eq!(
        p.accept(image_op, names(&["safe.css"])),
        Err(Error::Malformed)
    );
    p.accept(image_op, names(&["img.jpg"])).unwrap();
    let png = include_bytes!("../../../tests/fixtures/pattern.png");
    assert!(p.attach("img.jpg", MediaType::Jpeg, png.to_vec()).is_err());
    p.attach("img.jpg", MediaType::Png, png.to_vec()).unwrap();
    assert_eq!(p.finish().unwrap().resources.len(), 2);
}

#[test]
fn missing_names_and_wire_overhead_consume_the_same_budget() {
    let mut p = page();
    let (op, _) = p.begin(Phase::Sheets).unwrap();
    p.accept(op, names(&["s"])).unwrap();
    p.omit("s").unwrap();
    let (op, _) = p.begin(Phase::Images).unwrap();
    let names = |n| References {
        names: (0..n).map(|i| format!("img{i}")).collect(),
    };
    // The omitted sheet took one of 64 places, so the last picture is dropped.
    p.accept(op, names(64)).unwrap();
    for n in 0..62 {
        p.omit(&format!("img{n}")).unwrap();
    }
    // Six header bytes, seven HTML bytes, seven item header bytes, five name bytes.
    let mut bytes = vec![0; (1 << 20) - 25];
    bytes[..6].copy_from_slice(b"GIF89a");
    let mut extra = bytes.clone();
    extra.push(0);
    assert_eq!(p.attach("img62", MediaType::Gif, extra), Err(Error::Limit));
    p.attach("img62", MediaType::Gif, bytes).unwrap();
    let packet = p.finish().unwrap();
    let mut wire = vec![];
    packet.write(&mut wire, id(3)).unwrap();
    assert_eq!(wire.len(), 32 + (1 << 20));
}
