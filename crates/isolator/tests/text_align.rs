#![cfg(feature = "embedded")]

use protocol::{Error, Failure, Operation, PageFrame, PageRequest, Resource, Window, render::Mode};

fn render(body: &str, mask: u8, offset: u32) -> Result<PageFrame, Error> {
    let request = PageRequest {
        window: Window {
            width: 100,
            height: 40,
            offset,
        },
        html: format!("<link rel=stylesheet href=base>{body}").into_bytes(),
        style_blocks: mask,
        resources: [(
            "base".into(),
            Resource::Sheet("body{margin:0;line-height:20px}img{background:red}".into()),
        )]
        .into(),
    };
    let id = Operation::new(1, 1, 8).unwrap();
    let mut bytes = Vec::new();
    request.write(&mut bytes, id).unwrap();
    let guest = isolator::serve(8, id.ids(), &bytes).unwrap();
    let mut native = Vec::new();
    protocol::render::serve(Mode::Page, id, &bytes[..], &mut native).unwrap();
    assert!(guest == native, "mask {mask}, offset {offset}");
    PageFrame::read(&guest[..], id, request.window)
}

#[test]
fn masks_move_each_image_background_and_hit_in_document_coordinates() {
    // The linked sheet fixes both line boxes even if the element and
    // attribute are blocked. Empty image slots need no external resource.
    let html = "<style>body{text-align:center}</style>\
        <div style='text-align:end'><a href=one><img width=20 height=20></a></div>\
        <div><a href=two><img width=20 height=20></a></div>";
    for (mask, first, second) in [(0, 80, 40), (1, 80, 0), (2, 40, 40), (3, 0, 0)] {
        let frame = render(html, mask, 0).unwrap();
        let band = render(html, mask, 10).unwrap();
        assert_eq!(frame.content_height, 40);
        assert!(band.rgba[..12000] == frame.rgba[4000..]);
        for y in 0..40 {
            let (left, link) = if y < 20 {
                (first, "one")
            } else {
                (second, "two")
            };
            for x in 0..100 {
                let inside = (left..left + 20).contains(&x);
                let pixel = if inside { [255, 0, 0, 255] } else { [255; 4] };
                let start = usize::from(y * 100 + x) * 4;
                assert_eq!(
                    &frame.rgba[start..start + 4],
                    &pixel,
                    "mask {mask} at {x},{y}"
                );
                assert_eq!(frame.hit_test(x, y), inside.then_some(link));
                if y >= 10 {
                    assert_eq!(band.hit_test(x, y - 10), inside.then_some(link));
                }
            }
        }
    }
}

#[test]
fn hanging_spaces_preserve_the_full_run_budget_and_recover() {
    let page = |n: usize| {
        render(
            &format!(
                "<div style='text-align:right;white-space:pre-wrap'>a{}word</div>",
                " ".repeat(n - 1)
            ),
            0,
            0,
        )
    };
    let before = page(4095).unwrap();
    assert_eq!(page(4096).unwrap().content_height, 40);
    assert!(matches!(page(4097), Err(Error::Rejected(Failure::Layout))));
    assert!(page(4095).unwrap() == before);
}
