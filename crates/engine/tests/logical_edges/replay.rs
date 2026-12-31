use engine::{
    css, html,
    image::Images,
    paint::{PaintError, Painter, View},
    styled,
};

#[test]
fn nested_link_reflows_from_one_map_and_recovers_after_cancel() {
    let page = b"<style>body{margin:0}main{display:flow-root;width:50%;margin-inline:auto}\
        a{display:flow-root;background:red;width:50%;margin-inline:auto;\
        margin-block:calc(10% - 4px) 5%;padding-inline:calc(10% - 12px) 4px;\
        padding-block:5% 2px}div{height:6px;background:blue}</style>\
        <main><a href=details><div></div></a></main>";
    let doc = html::parse([page.as_slice()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let mut painter = Painter::new().unwrap();
    let images = Images::default();

    // The nested basis doubles from 80 to 160 px. Left padding crosses
    // zero, so centering must use the clamped sum at each new width.
    let small = (160, 20, 58..102, 4..16, 58..98, 8..14);
    let large = (320, 36, 116..204, 12..28, 120..200, 20..26);
    for (width, height, outer_x, outer_y, inner_x, inner_y) in [small.clone(), large, small] {
        let scene = styled::layout(&doc, &styles, width as f64, &|_, _| unreachable!());
        assert_eq!(scene.links, ["details"]);
        assert_eq!(scene.height, f64::from(height));
        let view = View {
            width,
            height: 40,
            scale: 1.,
            scroll: 0.,
            focus: None,
        };
        // Interrupt the replay before publication. The next render must
        // reconstruct the whole link, including pixels vacated on resize.
        let mut visits = 0;
        assert_eq!(
            painter.render_with_cancel(&scene, &images, view, || {
                visits += 1;
                visits == 3
            }),
            Err(PaintError::Cancelled)
        );
        let frame = painter.render(&scene, &images, view).unwrap();
        for (i, pixel) in frame.chunks_exact(4).enumerate() {
            let (x, y) = (i % width, i / width);
            let linked = outer_x.contains(&x) && outer_y.contains(&y);
            let expected = if inner_x.contains(&x) && inner_y.contains(&y) {
                [0, 0, 255, 255]
            } else if linked {
                [255, 0, 0, 255]
            } else {
                [255; 4]
            };
            assert_eq!(pixel, expected, "{width} at {x},{y}");
            assert_eq!(
                scene.hit_test(x as f64, y as f64),
                linked.then_some(0),
                "{width} at {x},{y}"
            );
        }
    }
}

#[test]
fn over_budget_second_calculation_cannot_replace_either_side() {
    let check = |sum: &str, expected: Option<f64>| {
        let style = super::subject("", &format!("padding-block:9px calc({sum})!important"));
        let (top, bottom) = expected.map_or((5., 7.), |v| (9., v));
        assert_eq!(style.padding().top, css::Length::Px(top));
        assert_eq!(style.padding().bottom, css::Length::Px(bottom));
        assert_eq!(style.width(), css::Length::Px(73.));
    };
    for terms in [31, 32, 33] {
        // The sum is one length before any limit on its terms applies.
        check(&vec!["1px"; terms].join(" + "), Some(terms as f64));
    }
    for bytes in [1023, 1024, 1025] {
        check(&format!("1px{}", " ".repeat(bytes - 3)), Some(1.));
    }
}

#[test]
fn rollback_selects_ua_edges_and_does_not_extend_border_syntax() {
    let sheet = "#x{margin-block:4px!important;padding:2px!important;border:3px solid}";
    let inline = "margin-top:revert!important;margin-block-end:unset!important;\
        padding-inline-start:revert!important;padding-inline-end:initial!important;\
        border-inline-start-width:10px;border-block-width:4px;\
        margin:1px revert!important;padding:revert-layer 3px!important";
    let style = super::subject(sheet, inline);
    let px = |v: [f64; 4]| css::Edges::from(v.map(css::Length::Px));
    assert_eq!(style.margin(), px([12., 2., 0., 4.]));
    assert_eq!(style.padding(), px([2., 0., 2., 40.]));
    // One logical side of a border has a physical one. A pair of them does
    // not, so that declaration has no effect.
    assert_eq!(
        style.border_width,
        css::Edges {
            left: 10.,
            ..css::Edges::all(3.)
        }
    );
}
