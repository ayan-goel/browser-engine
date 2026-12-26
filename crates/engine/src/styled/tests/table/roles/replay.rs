use super::*;

#[test]
fn moved_tables_resolve_percentages_in_the_receiving_block_and_replay() {
    let mut painter = Painter::new().unwrap();
    let images = Images::default();
    for width in [320, 1024] {
        let mut draw = |role: &str| {
            let grid = format!(
                "<a href=go id=x style='display:{role};width:50%;background:blue'>\
                <t style='background:red'>T</t><k style='width:30px'></k><c>X</c></a>"
            );
            let html = if role.contains("run-in") {
                format!("{grid}<div>Y</div>")
            } else {
                format!("<div>{grid}Y</div>")
            };
            let scene = render(
                &format!("{STYLE}{ROLES}<style>div{{padding:5px;width:50%}}</style>{html}"),
                width as f64,
            );
            let end = (width / 4 + 5) as f64;
            assert_eq!(scene.hit_test(end - 1., 5.), Some(0));
            assert_eq!(scene.hit_test(end - 1., 44.), Some(0));
            assert_eq!(scene.hit_test(end, 44.), None);
            assert_eq!(scene.anchors["x"], 5.);
            let view = View {
                width,
                height: 64,
                scale: 1.,
                scroll: 0.,
                focus: None,
            };
            let pixels = painter.render(&scene, &images, view).unwrap();
            assert_eq!(
                painter.render_with_cancel(&scene, &images, view, || true),
                Err(PaintError::Cancelled)
            );
            assert_eq!(painter.render(&scene, &images, view).unwrap(), pixels);
            (scene, pixels)
        };
        let reference = draw("inline-table");
        for value in [
            "inline table",
            "table inline",
            "run-in table",
            "table run-in",
        ] {
            let actual = draw(value);
            assert_eq!(actual.0, reference.0, "{value}");
            assert!(actual.1 == reference.1, "{value}");
        }
    }
}

#[test]
fn deep_intrinsic_and_image_work_is_independent_of_table_depth() {
    // The implied html and body plus the image occupy three levels.
    for count in [1, 252, 253, 254] {
        let page = format!("{STYLE}{ROLES}{}<img alt=A>", "<s>".repeat(count));
        let result = parse([page.as_bytes()], None);
        if count == 254 {
            assert_eq!(
                result.unwrap_err(),
                crate::html::ParseError::Limit("nesting")
            );
            continue;
        }
        let doc = result.unwrap();
        let styles = crate::css::compute(&doc, &|_| None);
        for pic in [
            None,
            Some(Picture {
                index: 0,
                width: 40,
                height: 20,
            }),
        ] {
            let calls = std::cell::Cell::new(0);
            let measures = std::cell::Cell::new(0);
            let scene = with_images(
                &doc,
                &styles,
                320.,
                &|s, _| {
                    measures.set(measures.get() + 1);
                    s.len() as f64 * 10.
                },
                &|_| {
                    calls.set(calls.get() + 1);
                    pic
                },
            );
            assert_eq!(calls.get(), 1);
            assert!(measures.get() <= 4, "{}", measures.get());
            assert_eq!(scene.items.len(), 1);
            assert_eq!(
                scene.items[0].bounds.width,
                if pic.is_some() { 40. } else { 10. }
            );
        }
    }
}

#[test]
fn an_inline_table_alone_does_not_trigger_a_document_intrinsic_pass() {
    let page = format!("{STYLE}{ROLES}P<s>A</s>");
    let doc = parse([page.as_bytes()], None).unwrap();
    let styles = crate::css::compute(&doc, &|_| None);
    let outside = std::cell::Cell::new(0);
    let inside = std::cell::Cell::new(0);
    let scene = layout(&doc, &styles, 320., &|text, _| {
        match text {
            "P" => outside.set(outside.get() + 1),
            "A" => inside.set(inside.get() + 1),
            _ => panic!("unexpected measurement {text}"),
        }
        10.
    });
    assert_eq!(positions(&scene), [("P", 0., 0.), ("A", 10., 0.)]);
    // The grid owns two probes and final placement. An extra flow-root
    // measurement would revisit both the cell and the outer paragraph.
    assert_eq!((outside.get(), inside.get()), (1, 3));
}

#[test]
fn inline_table_inside_an_auto_flow_root_reserves_both_intrinsic_bounds() {
    let page = format!(
        "{STYLE}{ROLES}<a href=go style='display:inline-block'>\
        <s><k style='width:30px'></k><c>AA BB</c><c>C</c></s></a>"
    );
    // The column asks for 30 px, wraps its text and gives way to its longest
    // word. It never grows past its own width.
    for (available, width, height) in [(30., 30., 40.), (55., 40., 40.), (90., 40., 40.)] {
        let scene = render(&page, available);
        assert_eq!(scene.height, height);
        assert_eq!(scene.hit_test(width - 1., height - 1.), Some(0));
        assert_eq!(scene.hit_test(width, height - 1.), None);
        assert_eq!(scene.runs.last().unwrap().x, width - 10.);
    }
}
