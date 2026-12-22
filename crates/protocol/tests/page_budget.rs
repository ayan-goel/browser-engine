//! The broker's pipe and the renderer's packet share one set of numbers.
use protocol::{Assembly, Operation, Phase, RasterRequest, References, Resource};
use resources::{MediaType, page};
use std::io;

#[test]
fn document_limit_matches_the_interpreted_page_contract() {
    // The Wasm guest cannot depend on the broker. Keep this comparison
    // explicit so neither endpoint can unilaterally admit larger pages.
    assert_eq!(page::HTML, protocol::PageRequest::MAX_HTML);
}

#[test]
fn the_renderer_takes_the_heaviest_sheet_the_broker_delivers() {
    for size in [page::SHEET, page::SHEET + 1] {
        let mut assembly = Assembly::new(1, 1, 320, 240, b"<p>x".to_vec()).unwrap();
        let (id, _) = assembly.begin(Phase::Sheets).unwrap();
        let names = References {
            names: vec!["a.css".into()],
        };
        assembly.accept(id, names).unwrap();
        let result = assembly.attach("a.css", MediaType::Css, vec![b' '; size]);
        assert_eq!(result.is_ok(), size == page::SHEET);
    }
}

#[test]
fn a_packet_holds_exactly_the_shared_page_total() {
    let id = Operation::new(1, 1, 3).unwrap();
    let mut request = RasterRequest {
        width: 320,
        height: 240,
        html: vec![],
        resources: Default::default(),
    };
    // Axes and the HTML length take six bytes. A record adds seven and its
    // one-byte name, so this image fills the payload to the last byte.
    let room = page::PACKET - 6 - 8;
    for size in [room, room + 1] {
        let image = Resource::Image(vec![0; size]);
        request.resources.insert("a".into(), image);
        assert_eq!(request.write(io::sink(), id).is_ok(), size == room);
    }
}
