//! Ordinary page details inside the interpreted renderer.
//! Every guest reply must equal the native v4 reply byte for byte.
#![cfg(feature = "embedded")]

use protocol::{Operation, PageFrame, PageRequest, Window, render::Mode};

const WINDOW: Window = Window {
    width: 200,
    height: 160,
    offset: 0,
};

fn draw(html: &str, mask: u8, offset: u32) -> PageFrame {
    let window = Window { offset, ..WINDOW };
    let id = Operation::new(1, 1, 8).unwrap();
    let request = PageRequest {
        window,
        style_blocks: mask,
        html: html.as_bytes().to_vec(),
        resources: Default::default(),
    };
    let mut bytes = Vec::new();
    request.write(&mut bytes, id).unwrap();
    let guest = isolator::serve(8, id.ids(), &bytes).unwrap();
    let mut native = Vec::new();
    protocol::render::serve(Mode::Page, id, &bytes[..], &mut native).unwrap();
    assert!(guest == native, "mask {mask}, offset {offset}");
    PageFrame::read(&guest[..], id, window).unwrap()
}

#[test]
fn page_details_match_the_native_reply_and_move_their_links() {
    let page = "<!doctype html><style>body{margin:0}.c{display:flex;flex-direction:column}</style>\
        <div style='display:flex'><div class=c>a<a href=x style='margin-top:auto'>b</a></div>\
        <div>c<br>d<br>e&hellip;</div></div><p>well-known&mdash;state-of-the-art words \
        <img width=300 height=100 style='width:30px;height:auto;vertical-align:middle'> on</p>\
        <fieldset><legend>t</legend><input value=v><button>go <b>now</b></button></fieldset>\
        <details><summary>s</summary><code>f</code></details><font size=5>g</font>";
    for mask in 0..4 {
        for offset in [0, 40, 120] {
            draw(page, mask, offset);
        }
    }
    let card = "<!doctype html><style>body{margin:0;font:16px/20px serif}</style>\
        <div style='display:flex'><div style='display:flex;flex-direction:column;width:60px'>\
        <a href=x style='margin-top:auto'>bbb</a></div><div>c<br>d<br>e</div></div>";
    let frame = draw(card, 0, 0);
    // The link sits on the third line of the row and nowhere else.
    assert_eq!(
        (frame.hit_test(5, 10), frame.hit_test(5, 50)),
        (None, Some("x"))
    );
}

#[test]
fn static_form_boxes_match_native_paint_and_clip_links() {
    let page = "<!doctype html><style>body{margin:0}textarea{display:block}</style>\
        <a href=x><textarea rows=1 cols=6>first\nsecond</textarea></a>\
        <select><option>one<option selected>two</select>\
        <select multiple><option selected>a<option disabled>b</select>\
        <textarea placeholder='words here'></textarea><input placeholder=mail>";
    for mask in 0..4 {
        for offset in [0, 12, 40] {
            draw(page, mask, offset);
        }
    }
    let frame = draw(page, 0, 0);
    assert_eq!(frame.hit_test(6, 6), Some("x"));
    assert_eq!(frame.hit_test(6, 24), None);
}
