//! The broker's pipe and the renderer's packet share one set of numbers.
use protocol::{Operation, Phase, RasterRequest, References, Resource};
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
        let window = protocol::Window {
            width: 320,
            height: 240,
            offset: 0,
        };
        let mut assembly = protocol::PageAssembly::new(1, 1, window, b"<p>x".to_vec()).unwrap();
        let id = Operation::new(1, 1, 1).unwrap();
        assembly.begin(Phase::Sheets, id).unwrap();
        let names = References {
            names: vec!["a.css".into()],
        };
        assembly.accept(id, names).unwrap();
        let result = assembly.attach("a.css", MediaType::Css, vec![b' '; size]);
        assert_eq!(result.is_ok(), size == page::SHEET);
    }
}

#[test]
fn a_fixture_packet_keeps_its_own_total() {
    let id = Operation::new(1, 1, 3).unwrap();
    let mut request = RasterRequest {
        width: 320,
        height: 240,
        html: vec![],
        resources: Default::default(),
    };
    // Axes and the HTML length take six bytes. A record adds seven and its
    // one-byte name, so this image fills the payload to the last byte.
    let room = (1 << 20) - 6 - 8;
    for size in [room, room + 1] {
        let image = Resource::Image(vec![0; size]);
        request.resources.insert("a".into(), image);
        assert_eq!(request.write(io::sink(), id).is_ok(), size == room);
    }
}

fn scanning_images() -> protocol::PageAssembly {
    let window = protocol::Window {
        width: 2,
        height: 3,
        offset: 0,
    };
    let mut page = protocol::PageAssembly::with_style_blocks(1, 2, window, vec![b' '], 3).unwrap();
    let sheets = Operation::new(1, 2, 7).unwrap();
    page.begin(Phase::Sheets, sheets).unwrap();
    page.accept(
        sheets,
        References {
            names: vec!["s".into()],
        },
    )
    .unwrap();
    page.omit("s").unwrap();
    let images = Operation::new(1, 2, 9).unwrap();
    let scan = page.begin(Phase::Images, images).unwrap();
    assert!(scan.request.resources.is_empty());
    page
}

#[test]
fn v4_omissions_consume_names_across_both_phases() {
    let images = Operation::new(1, 2, 9).unwrap();
    for count in [126, 127, 128] {
        let mut page = scanning_images();
        let names = (0..count).map(|i| format!("img{i}")).collect();
        page.accept(images, References { names }).unwrap();
        // The omitted sheet used one of 128 places. The last picture has none.
        for i in 0..count.min(127) {
            page.omit(&format!("img{i}")).unwrap();
        }
        assert_eq!(page.next_name(), None);
        assert!(page.finish().unwrap().resources.is_empty());
    }
}

#[test]
fn v4_overflow_leaves_no_bytes_and_an_explicit_omission_can_finish() {
    // Window, policy, length, one HTML byte, record header and one name
    // all count against the payload. The common 32-byte header is separate.
    let packet = page::PACKET + page::HTML;
    let room = packet - (8 + 1 + 4 + 1 + 7 + 1);
    for size in [room - 1, room, room + 1] {
        let mut page = scanning_images();
        let images = Operation::new(1, 2, 9).unwrap();
        page.accept(
            images,
            References {
                names: vec!["i".into()],
            },
        )
        .unwrap();
        // Only the signature matters at assembly. No image decode is attempted.
        let mut gif = vec![0; size];
        gif[..6].copy_from_slice(b"GIF89a");
        let result = page.attach("i", MediaType::Gif, gif);
        if size > room {
            assert_eq!(result, Err(protocol::Error::Limit));
            assert_eq!(page.next_name(), Some("i"));
            page.omit("i").unwrap();
        } else {
            result.unwrap();
        }
        let packet = page.finish().unwrap();
        assert_eq!(packet.style_blocks, 3);
        assert_eq!(packet.resources.contains_key("i"), size <= room);
        let mut bytes = vec![];
        packet
            .write(&mut bytes, Operation::new(1, 2, 10).unwrap())
            .unwrap();
        let record = if size > room { 0 } else { 8 + size };
        assert_eq!(bytes.len(), 32 + 14 + record);
    }
}
