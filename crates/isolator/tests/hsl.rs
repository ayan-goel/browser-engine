#![cfg(feature = "embedded")]

use protocol::{Error, Failure, Operation, PageFrame, PageRequest, Resource, Window, render::Mode};

fn page(html: &str, mask: u8) -> Result<PageFrame, Error> {
    let id = Operation::new(1, 1, 8).unwrap();
    let window = Window {
        width: 16,
        height: 8,
        offset: 0,
    };
    let mut request = PageRequest {
        window,
        style_blocks: mask,
        html: html.as_bytes().to_vec(),
        resources: Default::default(),
    };
    // Keep geometry independent of either inline source so even an
    // invisible link has the same destination under both restrictions.
    request.resources.insert(
        "base".into(),
        Resource::Sheet(
            "body{margin:0;background:black}a{display:flow-root;width:12px;height:4px}\
            #ghost{background:hsla(30,100%,50%,0%)}"
                .into(),
        ),
    );
    let mut bytes = Vec::new();
    request.write(&mut bytes, id).unwrap();
    let guest = isolator::serve(8, id.ids(), &bytes).unwrap();
    let mut native = Vec::new();
    protocol::render::serve(Mode::Page, id, &bytes[..], &mut native).unwrap();
    assert!(guest == native, "native mismatch for mask {mask}");
    PageFrame::read(&guest[..], id, window)
}

#[test]
fn hsl_layers_follow_both_style_masks_and_keep_transparent_hits() {
    let html = "<link rel=stylesheet href=base>\
        <style>:root{--h:-240deg}body{background:hsl(200grad 100% 50%)}\
        a{background:hsla(0,100%,50%,.5)}</style>\
        <a href=apply style='background:hsl(var(--h,-120deg) 100% 50%/50%);\
        background:hsl(30,100%,50%/.5)'></a><a id=ghost href=back></a>";
    for (mask, inside, outside) in [
        (0, 0x00ff7fff_u32, 0x00ffffff_u32),
        (1, 0x000080ff, 0x000000ff),
        (2, 0x807f7fff, 0x00ffffff),
        (3, 0x000000ff, 0x000000ff),
    ] {
        let frame = page(html, mask).unwrap();
        assert_eq!(frame.rgba.len(), 16 * 8 * 4);
        for (i, pixel) in frame.rgba.chunks_exact(4).enumerate() {
            let (x, y) = ((i % 16) as u16, (i / 16) as u16);
            let link = (x < 12).then_some(if y < 4 { "apply" } else { "back" });
            let color = if link == Some("apply") {
                inside
            } else {
                outside
            };
            assert_eq!(pixel, color.to_be_bytes(), "mask {mask} at {x},{y}");
            assert_eq!(frame.hit_test(x, y), link, "mask {mask} at {x},{y}");
        }
    }
}

#[test]
fn empty_plain_block_matches_hex_even_without_a_decoration() {
    // A plain block can omit its hit surface when every decoration is
    // transparent. Check the existing hex path independently of flow roots.
    let draw = |value: &str| {
        page(
            &format!(
                "<link rel=stylesheet href=base><a href=back \
                 style='display:block;background:{value}'></a>"
            ),
            0,
        )
        .unwrap()
    };
    let clear = draw("#ff800000");
    assert_eq!(clear.hit_test(0, 0), None);
    assert!(draw("hsla(30,100%,50%,0%)") == clear);
    let solid = draw("#ff8000");
    assert_eq!(solid.hit_test(0, 0), Some("back"));
    assert!(draw("hsl(30 100% 50%)") == solid);
}

#[test]
fn nested_theme_at_the_depth_limit_recovers_after_document_refusal() {
    let draw = |depth| {
        page(
            &format!(
                "<link rel=stylesheet href=base><style>:root{{--tone:210 50% 40%}}\
                 div{{color:hsl(var(--tone))}}</style>{}\
                 <i style='display:block;height:8px;background:currentcolor'></i>",
                "<div>".repeat(depth)
            ),
            0,
        )
    };
    let reference = draw(1).unwrap();
    assert_eq!(reference.rgba, [51, 102, 153, 255].repeat(16 * 8));
    assert!(draw(252).unwrap() == reference);
    assert!(draw(253).unwrap() == reference);
    assert!(matches!(draw(254), Err(Error::Rejected(Failure::Document))));
    assert!(draw(1).unwrap() == reference);
}
