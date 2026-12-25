use super::*;

#[test]
fn whitespace_before_and_after_levels_is_not_a_word_boundary() {
    let padded = format!("{STYLES}Q<ruby> \n<rb>A</rb> \n<rt>xy</rt> \n</ruby>Z");
    let tight = format!("{STYLES}Q<ruby><rb>A</rb><rt>xy</rt></ruby>Z");
    for width in [20., 320.] {
        assert_eq!(render(&padded, width), render(&tight, width));
    }
}

#[test]
fn leading_absorbs_annotations_and_outside_markers_follow_bases() {
    let tall = format!(
        "{STYLES}<div style='line-height:40px'>\
        <ruby><rb>A</rb><rt>x</rt></ruby></div>"
    );
    let scene = render(&tall, 320.);
    assert_eq!(scene.height, 40.);
    assert_eq!(positions(&scene), [("A", 0., 10.), ("x", 0., 0.)]);
    let marked = format!(
        "{STYLES}<div style='display:list-item'>\
        <ruby><rb>A</rb><rt>x</rt></ruby></div>"
    );
    let scene = render(&marked, 320.);
    assert_eq!(scene.runs[0].text, "•");
    assert_eq!(scene.runs[0].y, 10.);
    assert_eq!(scene.runs[1].y, 10.);
    assert_eq!(scene.runs[2].y, 0.);
}

#[test]
fn deep_inline_styles_preserve_links_without_recursing_into_layout() {
    let page = format!(
        "{STYLES}<a href=next><ruby><rb>{}A{}</rb>\
        <rt><span style='display:contents;color:red'>x</span></rt></ruby></a>",
        "<b>".repeat(200),
        "</b>".repeat(200)
    );
    let scene = render(&page, 320.);
    assert_eq!(positions(&scene), [("A", 0., 10.), ("x", 0., 0.)]);
    assert_eq!(scene.links, ["next"]);
    assert_eq!(scene.hit_test(0., 0.), Some(0));
    assert_eq!(scene.hit_test(0., 29.), Some(0));
    assert_eq!(scene.hit_test(0., 30.), None);
}

#[test]
fn an_unsupported_row_replays_all_visits_in_order() {
    for content in [
        "<br>",
        "<img width=16 height=16>",
        "<div>block</div>",
        "<span style='white-space:pre'>  two</span>",
        "<span style='white-space:pre-line'>a\nb</span>",
    ] {
        let body = format!(
            "<ruby><rb><a href=a id=base>A{content}</a></rb>\
            <rt><a href=b id=note>B</a></rt></ruby>"
        );
        let reference = format!("{STYLES}<style>ruby,rb,rt{{display:inline}}</style>{body}");
        assert_eq!(
            render(&format!("{STYLES}{body}"), 320.),
            render(&reference, 320.),
            "{content}"
        );
    }
}

#[test]
fn over_budget_note_refuses_paint_before_recovery() {
    let mut painter = Painter::new().unwrap();
    let view = View {
        width: 80,
        height: 80,
        scale: 1.,
        scroll: 0.,
        focus: None,
    };
    for count in [4095, 4096, 4097, 1] {
        let page = format!("{STYLES}<ruby>A<rt>{}</rt></ruby>", "x".repeat(count));
        let doc = parse([page.as_bytes()], None).unwrap();
        let styles = crate::css::compute(&doc, &|_| None);
        let scene = layout(&doc, &styles, 80., &painter.line_measure());
        assert_eq!(
            painter.render(&scene, &Images::default(), view).is_ok(),
            count <= 4096
        );
    }
}

#[test]
fn table_uses_annotation_advance_and_height_once_after_run_in_fixup() {
    let page = format!(
        "{STYLES}<style>g{{display:table}}r{{display:table-row}}c{{display:table-cell;vertical-align:top}}</style>\
         <g><r><c><ruby style='display:run-in ruby'><rb>A</rb><rt><a href=n>xyz</a></rt></ruby>\
         <div>B</div></c><c><a href=right>C</a></c></r><r><c>D</c><c>E</c></r></g>"
    );
    for width in [40., 320.] {
        let scene = render(&page, width);
        assert_eq!(scene.links, ["n", "right"]);
        assert_eq!(
            positions(&scene),
            [
                ("A", 10., 10.),
                ("xyz", 0., 0.),
                ("B", 30., 10.),
                ("C", 40., 0.),
                ("D", 0., 30.),
                ("E", 40., 30.)
            ]
        );
        assert_eq!(scene.hit_test(5., 1.), Some(0));
        assert_eq!(scene.hit_test(41., 1.), Some(1));
    }
}
