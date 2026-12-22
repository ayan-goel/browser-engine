use super::*;

fn fills(scene: &Scene, color: u32) -> Vec<Rect> {
    scene
        .items
        .iter()
        .filter(|item| item.paint == Paint::Fill { color })
        .map(|item| item.bounds)
        .collect()
}

#[test]
fn inline_edges_wrap_with_their_words_and_slice_across_lines() {
    // The first two words fit exactly at 320. The third fits only on a fresh line.
    let source = "<body style='margin:0;line-height:20px'>\
        <a href='x' style='margin:0 3px 0 5px;padding:0 4px 0 3px;\
        border:2px solid red;background-color:blue'>123456789012345 123456789012345 1234</a>!";
    for width in [320., 1024.] {
        let scene = render(source, width);
        assert_eq!(scene.runs[0].x, 10.);
        let mut first = Rect {
            x: 5.,
            y: -2.,
            width: 371.,
            height: 24.,
        };
        let mut backgrounds = Vec::new();
        if width == 320. {
            first.width = 315.;
            backgrounds.push(first);
            backgrounds.push(Rect {
                x: 0.,
                y: 18.,
                width: 46.,
                height: 24.,
            });
            assert_eq!(scene.runs[1].x, 0.);
            assert_eq!(scene.runs[1].y, 20.);
            assert_eq!(scene.runs[2].x, 49.);
            assert_eq!(scene.hit_test(45., 30.), Some(0));
            assert_eq!(scene.hit_test(46., 30.), None);
        } else {
            backgrounds.push(first);
            assert_eq!(scene.runs[1].x, 379.);
        }
        assert_eq!(fills(&scene, 0x0000ffff), backgrounds);
        let borders = fills(&scene, 0xff0000ff);
        assert_eq!(borders.len(), 2 * backgrounds.len() + 2);
        assert_eq!(
            borders[2],
            Rect {
                x: 5.,
                y: 0.,
                width: 2.,
                height: 20.
            }
        );
        assert_eq!(scene.hit_test(4., 10.), None);
        assert_eq!(scene.hit_test(5., 10.), Some(0));
        assert_eq!(scene.hit_test(8., 10.), Some(0));
    }
}

#[test]
fn trailing_edge_moves_whole_nested_word_and_its_ids() {
    let source = "<body style='margin:0;line-height:20px'>\
        <div style='height:10px;margin-bottom:8px'></div>\
        1234567890123456789012345678 <a id='target' href='x' style='padding-right:1px'>\
        <b id='child'>ab</b>c</a><br><span id='target'>after</span>";
    for width in [320., 1024.] {
        let scene = render(source, width);
        let y = if width == 320. { 38. } else { 18. };
        assert_eq!(scene.anchors["target"], y);
        assert_eq!(scene.anchors["child"], y);
        assert_eq!(scene.runs.iter().find(|r| r.text == "ab").unwrap().y, y);
        let last = scene.runs.iter().find(|r| r.text == "c").unwrap();
        assert_eq!(last.y, y);
        assert_eq!(scene.hit_test(last.x + 10., y + 5.), Some(0));
    }
}

#[test]
fn nested_fragments_keep_paint_and_hit_order_across_forced_breaks() {
    let scene = render(
        "<body style='margin:0;line-height:20px'>\
        <a href='x' style='background-color:blue;padding:0 5px'>a\
        <b style='background-color:red;padding:0 3px'>b<br>c</b>d</a>\
        <span style='margin-left:-7px;background-color:green'>z</span>",
        320.,
    );
    let blue = Paint::Fill { color: 0x0000ffff };
    let red = Paint::Fill { color: 0xff0000ff };
    for offset in [0, 4] {
        assert_eq!(scene.items[offset].paint, blue);
        assert_eq!(scene.items[offset].bounds.width, 28.);
    }
    assert_eq!(scene.items[2].paint, red);
    assert_eq!(scene.items[5].paint, red);
    assert_eq!(scene.items[2].bounds.x, 15.);
    assert_eq!(scene.items[5].bounds.x, 0.);
    assert_eq!(scene.hit_test(20., 25.), Some(0));
    assert_eq!(scene.hit_test(21., 25.), None);
}

#[test]
fn percentage_edges_use_content_width_even_for_empty_inlines() {
    for width in [320., 1024.] {
        let scene = render(
            "<body style='margin:0;width:50%'>\
            <a href='x' style='margin-left:25%;padding:0 12.5%;border:1px solid red'></a>x",
            width,
        );
        assert_eq!(scene.runs[0].x, width / 4. + 2.);
        assert_eq!(scene.hit_test(width / 8. + 2., 5.), Some(0));
        assert_eq!(scene.hit_test(width / 8. - 1., 5.), None);
    }
}

#[test]
fn wrapped_image_and_alt_have_independent_anchor_and_box_geometry() {
    let source = "<body style='margin:0;line-height:20px'>12345678901234567890123456789 \
        <a href='x'><img id='pic' alt='hi' style='padding:2px;border:1px solid red;margin:0 5px'></a>";
    let doc = parse([source.as_bytes()], None).unwrap();
    let styles = crate::css::compute(&doc, &|_| None);
    for width in [320., 1024.] {
        let y = if width == 320. { 20. } else { 0. };
        let origin = if width == 320. { 0. } else { 300. };
        let picture = Picture {
            index: 0,
            width: 20,
            height: 14,
        };
        let scene = with_images(&doc, &styles, width, &|s, _| s.len() as f64 * 10., &|_| {
            Some(picture)
        });
        let image = scene.items.last().unwrap();
        assert_eq!(scene.anchors["pic"], y);
        assert_eq!(image.paint, Paint::Image { index: 0 });
        assert_eq!(
            image.bounds,
            Rect {
                x: origin + 8.,
                y: y + 3.,
                width: 20.,
                height: 14.
            }
        );
        assert_eq!(scene.hit_test(origin + 4., y + 4.), None);
        assert_eq!(scene.hit_test(origin + 6., y + 4.), Some(0));
        let alt = render(source, width);
        assert_eq!(alt.anchors["pic"], y - 3.);
        assert_eq!(alt.runs.last().unwrap().x, origin + 8.);
    }
}

#[test]
fn collapsed_spaces_stay_with_their_owner_unless_discarded_at_a_break() {
    let source = "<body style='margin:0;line-height:20px'>12345678901234567890123456789\
        <a href='x' style='padding:0 5px;background-color:blue'> y </a>z";
    let wide = render(source, 1024.);
    let box_rect = fills(&wide, 0x0000ffff)[0];
    assert_eq!((box_rect.x, box_rect.width), (290., 40.));
    assert_eq!(wide.hit_test(291., 10.), Some(0));
    assert_eq!(wide.hit_test(329., 10.), Some(0));
    let narrow = render(source, 320.);
    // Only the trailing space is discarded. The leading one fits the first line exactly.
    let box_rect = fills(&narrow, 0x0000ffff)[0];
    assert_eq!((box_rect.x, box_rect.width), (290., 30.));
    assert_eq!(narrow.runs.last().unwrap().y, 20.);
}

#[test]
fn an_intervening_block_suspends_ancestor_decoration() {
    let scene = render(
        "<body style='margin:0;line-height:20px'>\
        <span style='background-color:blue;padding:0 5px'>a\
        <div>inside</div>b</span>",
        320.,
    );
    let backgrounds = fills(&scene, 0x0000ffff);
    assert_eq!(backgrounds.len(), 2);
    assert_eq!((backgrounds[0].y, backgrounds[0].width), (0., 15.));
    assert_eq!((backgrounds[1].y, backgrounds[1].width), (40., 15.));
}

#[test]
fn closing_markers_after_a_break_cannot_keep_a_leading_space_alive() {
    let scene = render(
        "<body style='margin:0;line-height:20px'>\
        <span id='a'>x<br> </span> y",
        320.,
    );
    assert_eq!(scene.runs[1].text, "y");
    assert_eq!((scene.runs[1].x, scene.runs[1].y), (0., 20.));
}

#[test]
fn nested_blocks_restore_both_pending_and_painted_inline_edges() {
    // The blue edge has painted once. The red edge must wait until both
    // child blocks close, including the empty block between text runs.
    let source = "<body style='margin:0;line-height:20px'>\
        <span style='background-color:blue;padding:0 3px'>a \
        <span id='pending' style='background-color:red;padding:0 2px'>\
        <div> b <div> c </div> d </div><div></div> e</span>f</span>\
        <div> g </div>";
    for width in [320., 1024.] {
        let scene = render(source, width);
        let positions: Vec<_> = scene
            .runs
            .iter()
            .map(|r| (r.text.as_str(), r.x, r.y))
            .collect();
        assert_eq!(
            positions,
            [
                ("a", 3., 0.),
                ("b", 0., 20.),
                ("c", 0., 40.),
                ("d", 0., 60.),
                ("e", 2., 80.),
                ("f", 14., 80.),
                ("g", 0., 100.),
            ]
        );
        assert_eq!(scene.anchors["pending"], 80.);
        assert_eq!(
            fills(&scene, 0xff0000ff),
            [Rect {
                x: 0.,
                y: 80.,
                width: 14.,
                height: 20.
            }]
        );
        let blue = fills(&scene, 0x0000ffff);
        assert_eq!(blue.len(), 2);
        assert_eq!((blue[0].y, blue[0].width), (0., 13.));
        assert_eq!((blue[1].y, blue[1].width), (80., 27.));
    }
}
