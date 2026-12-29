//! The embedded renderer must agree with native painting for every column.
#![cfg(feature = "embedded")]
use protocol::{
    Operation, PageFrame, PageRequest, Scale, Window,
    render::{self, Mode},
};

#[test]
fn panned_guest_matches_native_pixels_and_links() {
    let id = Operation::new(3, 5, 8).unwrap();
    let page = PageRequest {
        window: Window {
            width: 800,
            height: 200,
            offset: 0,
        },
        style_blocks: 0,
        html: br#"<style>body{margin:0}div{width:600px;background:#ddd}
            a{display:block;width:80px;margin-left:520px;background:green}</style>
            <div><a href="next">Next</a></div>"#
            .to_vec(),
        resources: Default::default(),
    };
    for left in [0, 200, 400, 600] {
        let (mut packet, mut native) = (vec![], vec![]);
        page.write_panned(&mut packet, id, Scale::new(20).unwrap(), left)
            .unwrap();
        render::serve(Mode::PagePanned, id, packet.as_slice(), &mut native).unwrap();
        let reply = isolator::serve(10, id.ids(), &packet).unwrap();
        assert!(reply == native);
        let frame = PageFrame::read_panned(reply.as_slice(), id, page.window, left).unwrap();
        assert_eq!(frame.pan.unwrap().limit, 400);
        assert_eq!(frame.hit_test(780, 3), (left >= 400).then_some("next"));
    }
}

#[test]
fn isolated_search_hits_preserve_only_the_key_and_action() {
    let id = Operation::new(6, 8, 10).unwrap();
    let page = PageRequest {
        window: Window {width: 640, height: 128, offset: 0},
        style_blocks: 3,
        html: br#"<table><tr><td><form action="//find.example.org/"><input name=q size=17></form></td></tr></table>"#.to_vec(),
        resources: Default::default(),
    };
    let (mut packet, mut native) = (vec![], vec![]);
    page.write_panned(&mut packet, id, Scale::new(20).unwrap(), 0)
        .unwrap();
    render::serve(Mode::PagePanned, id, packet.as_slice(), &mut native).unwrap();
    let reply = isolator::serve(10, id.ids(), &packet).unwrap();
    assert!(reply == native);
    let frame = PageFrame::read_panned(reply.as_slice(), id, page.window, 0).unwrap();
    let hit = frame.hit_test(48, 42).unwrap();
    assert_eq!(
        protocol::search_target(hit),
        Some(("q", "//find.example.org/"))
    );
}
