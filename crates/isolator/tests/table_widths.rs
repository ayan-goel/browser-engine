//! Shared table widths inside the interpreted renderer.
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
fn shared_columns_match_the_native_reply_and_move_their_links() {
    let page = "<!doctype html><style>body{margin:0}td{padding:0}table{border-spacing:0}</style>\
        <table width=100%><colgroup width=20><col><col width=25%></colgroup>\
        <tr><td>a<td><a href=x>b</a><td>c<tr><td colspan=2 width=60%>wide<td>d</table>\
        <table style='width:150px'><tr><td width=200>one<td width=100>two</table>";
    for mask in 0..4 {
        for offset in [0, 15, 40] {
            draw(page, mask, offset);
        }
    }
    let simple = "<!doctype html><style>body{margin:0}td{padding:0}table{border-spacing:0}</style>\
        <table width=100%><tr><td width=50>a<td><a href=x>b</a></table>";
    let frame = draw(simple, 0, 0);
    // The fixed column keeps 50 px and the other one starts right after it.
    assert_eq!(
        (frame.hit_test(48, 8), frame.hit_test(52, 8)),
        (None, Some("x"))
    );
}

#[test]
fn fixed_tracks_ignore_later_text_and_preserve_hits() {
    let page = "<!doctype html><style>body{margin:0}td{padding:0}table{border-spacing:0;\
        width:180px;table-layout:fixed}</style><table><tr><td colspan=2>a<td>b\
        <tr><td>c<td><a href=x>second</a><td>d<tr><td width=170>longwordhere\
        <td><span style='display:inline-block'>box</span><td>e</table>";
    for mask in 0..4 {
        for offset in [0, 15, 40] {
            draw(page, mask, offset);
        }
    }
    let frame = draw(page, 0, 0);
    assert_eq!(frame.hit_test(59, 26), None);
    assert_eq!(frame.hit_test(62, 26), Some("x"));
}

#[test]
fn automatic_spans_preserve_the_following_link() {
    let page = "<!doctype html><style>body{margin:0}td{padding:0}table{border-spacing:0}</style>\
        <table width=200><col width=25%><col><col style='background:lime'>\
        <tr><td colspan=2>left<td><a href=x>next</a></table>\
        <table width=200><tr><td width=60>a<td width=10%>b<td>c\
        <tr><td colspan=2>a heading that wraps over many short words<td>d</table>";
    for mask in 0..4 {
        for offset in [0, 15, 40] {
            draw(page, mask, offset);
        }
    }
    let frame = draw(page, 0, 0);
    assert_eq!(frame.hit_test(49, 8), None);
    assert_eq!(frame.hit_test(51, 8), Some("x"));
}
