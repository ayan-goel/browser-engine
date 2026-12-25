#![cfg(feature = "embedded")]

use protocol::{Error, Failure, Operation, PageFrame, PageRequest, Resource, Window, render::Mode};

const WIDTH: u16 = 120;
const HEIGHT: u16 = 100;
const RED: [u8; 4] = [255, 0, 0, 255];

// Compare complete guest and native replies before reading any pixel.
fn render(html: &str, sheet: &str, mask: u8, offset: u32) -> PageFrame {
    let base = "body{margin:0;font-size:20px;line-height:20px}a{display:block}";
    let request = PageRequest {
        window: Window {
            width: WIDTH,
            height: HEIGHT,
            offset,
        },
        html: format!("<link rel=stylesheet href=base>{html}").into_bytes(),
        style_blocks: mask,
        resources: [("base".into(), Resource::Sheet(format!("{base}{sheet}")))].into(),
    };
    let id = Operation::new(1, 1, 8).unwrap();
    let mut bytes = Vec::new();
    request.write(&mut bytes, id).unwrap();
    let guest = isolator::serve(8, id.ids(), &bytes).unwrap();
    let mut native = Vec::new();
    protocol::render::serve(Mode::Page, id, &bytes[..], &mut native).unwrap();
    assert!(guest == native, "mask {mask}, offset {offset}");
    PageFrame::read(&guest[..], id, request.window).unwrap()
}

fn at(frame: &PageFrame, x: u16, y: u16) -> [u8; 4] {
    let i = 4 * (usize::from(y) * usize::from(WIDTH) + usize::from(x));
    frame.rgba[i..i + 4].try_into().unwrap()
}

#[test]
fn style_masks_hide_a_link_and_show_its_child() {
    let html = "<style>a{visibility:hidden}</style>\
        <a href=x><b style='visibility:visible'></b></a>";
    let sheet = "a{background:red;padding-left:10px}b{display:block;width:20px;height:20px;background:blue}";
    for mask in 0..4 {
        let frame = render(html, sheet, mask, 0);
        assert_eq!(frame.content_height, 20);
        let (edge, inner) = match mask {
            0 => (None, Some("x")),
            2 => (None, None),
            _ => (Some("x"), Some("x")),
        };
        assert_eq!(frame.hit_test(5, 10), edge, "mask {mask}");
        assert_eq!(frame.hit_test(15, 10), inner, "mask {mask}");
        let color = if edge.is_some() { RED } else { [255; 4] };
        assert_eq!(at(&frame, 5, 10), color, "mask {mask}");
        let blue = if inner.is_some() {
            [0, 0, 255, 255]
        } else {
            [255; 4]
        };
        assert_eq!(at(&frame, 15, 10), blue, "mask {mask}");
    }
}

#[test]
fn style_masks_fade_overlapping_links_as_one_group() {
    let html = "<style>a{opacity:.2}</style><a href=x><b style='opacity:.4'></b></a>";
    let sheet =
        "a{background:red;height:40px}b{display:block;width:20px;height:20px;background:black}";
    // Mixed by hand over white, with the child fading into its red parent.
    for (mask, outer, inner) in [
        (0, [255, 204, 204], [235, 204, 204]),
        (1, [255, 0, 0], [153, 0, 0]),
        (2, [255, 204, 204], [204, 204, 204]),
        (3, [255, 0, 0], [0, 0, 0]),
    ] {
        let frame = render(html, sheet, mask, 0);
        assert_eq!(at(&frame, 60, 10)[..3], outer, "mask {mask}");
        assert_eq!(at(&frame, 10, 10)[..3], inner, "mask {mask}");
        assert_eq!(frame.hit_test(60, 39), Some("x"));
        assert_eq!(frame.hit_test(60, 40), None);
        let band = render(html, sheet, mask, 13);
        let row = usize::from(WIDTH) * 4;
        assert!(
            band.rgba[..87 * row] == frame.rgba[13 * row..],
            "mask {mask}"
        );
    }
}

fn serve(html: String, width: u16, height: u16) -> Result<PageFrame, Error> {
    let request = PageRequest {
        window: Window {
            width,
            height,
            offset: 0,
        },
        html: html.into_bytes(),
        style_blocks: 0,
        resources: Default::default(),
    };
    let id = Operation::new(1, 1, 8).unwrap();
    let mut bytes = Vec::new();
    request.write(&mut bytes, id).unwrap();
    let guest = isolator::serve(8, id.ids(), &bytes).unwrap();
    let mut native = Vec::new();
    protocol::render::serve(Mode::Page, id, &bytes[..], &mut native).unwrap();
    assert!(guest == native);
    PageFrame::read(&guest[..], id, request.window)
}

#[test]
fn a_page_past_the_group_limit_fails_and_the_next_one_recovers() {
    let page = |n: usize| {
        let open = "<div style='opacity:.9'>".repeat(n);
        serve(format!("{open}<a href=x>word</a>"), WIDTH, HEIGHT)
    };
    let before = page(16).unwrap();
    assert!(matches!(page(17), Err(Error::Rejected(Failure::Layout))));
    assert!(page(16).unwrap() == before);
}

#[test]
fn style_masks_change_a_shadow_without_moving_its_link() {
    let html = "<style>a{box-shadow:0 0 0 5px blue}</style>\
        <a href=x style='box-shadow:10px 0 red'></a>";
    let sheet = "a{margin:20px;width:40px;height:20px;background:black}";
    let (blue, white) = ([0, 0, 255, 255], [255; 4]);
    for (mask, left, right) in [
        (0, white, RED),
        (1, white, RED),
        (2, blue, blue),
        (3, white, white),
    ] {
        let frame = render(html, sheet, mask, 0);
        assert_eq!(at(&frame, 17, 30), left, "mask {mask}");
        assert_eq!(at(&frame, 62, 30), right, "mask {mask}");
        assert_eq!(at(&frame, 30, 30), [0, 0, 0, 255]);
        assert_eq!(frame.hit_test(59, 30), Some("x"));
        assert_eq!(frame.hit_test(60, 30), None);
    }
}

#[test]
fn blurred_cards_fit_the_worker_and_excess_blur_is_refused() {
    // Twelve cards with the two soft layers of a common utility sheet.
    let card = "<a href=x style='display:block;float:left;margin:15px;width:200px;height:120px;\
        border-radius:8px;box-shadow:0 10px 25px -5px rgb(0 0 0/.1),0 8px 10px -6px #0002'>card</a>";
    let grid = serve(card.repeat(12), 960, 640).unwrap();
    assert!(grid.rgba.iter().any(|&c| c > 200 && c < 255));
    let wide = |n: usize| {
        let arms = vec!["0 0 100px #000"; n].join(",");
        let style = "margin:120px;height:200px;border-radius:40px";
        serve(
            format!("<div style='{style};box-shadow:{arms}'></div>"),
            640,
            440,
        )
    };
    // One layer spends most of the budget. A second is refused up front.
    let before = wide(1).unwrap();
    assert!(matches!(wide(2), Err(Error::Rejected(Failure::Layout))));
    assert!(wide(1).unwrap() == before);
}
