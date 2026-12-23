use super::*;

#[test]
fn preserved_newline_keeps_run_in_outside_the_padded_receiver() {
    for mode in ["pre-line", "preserve-breaks nowrap", "break-spaces"] {
        let page = format!(
            "<body style='margin:0;line-height:20px;white-space:{mode}'>\
             <span style='display:run-in'>A</span>\n<div style='padding-left:5px'>B</div>"
        );
        assert_eq!(
            positions(&render(&page, 320.)),
            [("A", 0., 0.), ("B", 5., 20.)],
            "{mode}"
        );
    }
}

#[test]
fn nested_marked_run_in_matches_the_inline_marker_inside_the_receiver() {
    let page = |nested: &str| {
        format!(
            "<style>body,ol{{margin:0;padding:0;line-height:20px}}\
             a{{display:{nested} list-item}}</style>\
             <ol start=8><span style='display:run-in'><a href=first>AB</a></span>\
             <div style='padding-left:5px'><a href=second style='display:inline list-item'>CD</a></div></ol>"
        )
    };
    for width in [80., 320.] {
        let actual = render(&page("run-in"), width);
        let reference = render(&page("inline"), width);
        assert_eq!(actual, reference);
        assert_eq!(actual.links, ["first", "second"]);
        let labels: Vec<_> = actual.runs.iter().map(|r| r.text.as_str()).collect();
        assert_eq!(labels, ["8. ", "AB", "9. ", "CD"]);
        assert_eq!(actual.hit_test(5., 1.), Some(0));
        assert_eq!(actual.hit_test(34., 1.), Some(0));
    }
}

#[test]
fn spellings_match_an_authored_prefix_at_two_widths() {
    for width in [320, 1024] {
        let draw = |source: &str| {
            let scene = render(source, width as f64);
            let view = View {
                width,
                height: 80,
                scroll: 0.,
                scale: 1.,
                focus: None,
            };
            let images = Images::default();
            let mut painter = Painter::new().unwrap();
            let rgba = painter.render(&scene, &images, view).unwrap();
            assert_eq!(
                painter
                    .render_with_cancel(&scene, &images, view, || true)
                    .unwrap_err(),
                PaintError::Cancelled
            );
            (scene, rgba)
        };
        let header = "<style>body{margin:0;line-height:20px}div{width:25%;padding:4px}a{color:red;background:blue;padding-left:3px;list-style-type:decimal;text-decoration:none}</style>";
        for (label, values) in [
            ("", &["run-in", "run-in flow", "flow run-in"][..]),
            (
                "1. ",
                &[
                    "run-in list-item",
                    "list-item run-in",
                    "flow run-in list-item",
                    "run-in flow list-item",
                    "flow list-item run-in",
                    "run-in list-item flow",
                    "list-item run-in flow",
                    "list-item flow run-in",
                ][..],
            ),
        ] {
            // Generated markers have a separate measured run. A literal
            // prefix would shape its suffix space together with the word.
            let role = if label.is_empty() {
                "inline"
            } else {
                "inline list-item"
            };
            let expected = draw(&format!(
                "{header}<div><a href=next id=x style='display:{role}'>abc</a> defg</div>"
            ));
            if !label.is_empty() {
                let marker = &expected.0.runs[0];
                assert_eq!(marker.text, label);
                assert_eq!(
                    (marker.x, marker.y, marker.width, marker.link),
                    (7., 4., 30., Some(0))
                );
                assert_eq!(expected.0.runs[1].x, 37.);
            }
            assert_eq!(expected.0.height, if width == 320 { 48. } else { 28. });
            for value in values {
                let result = draw(&format!(
                    "{header}<a href=next id=x style='display:none;display:{value}'>abc</a><div> defg</div>"
                ));
                assert_eq!(result.0, expected.0, "{value}");
                assert!(result.1 == expected.1, "{value}");
            }
        }
    }
}
