use super::*;
use engine::{
    image::Images,
    layout::Paint,
    paint::{PaintError, Painter, View},
};

#[test]
fn labels_and_atomic_wrap_keep_clips_targets_and_source_links() {
    let source = "<body style='margin:0;line-height:20px'><label>Name<a href=go>\
        <input id=x value=abcdef style='width:32px;height:16px;color:red;padding:2px'></a></label>Z";
    for (width, x, y) in [(80., 32., 0.), (69., 0., 20.)] {
        let result = scene(source, width);
        assert_eq!(result.anchors["x"], y);
        assert_eq!(result.runs[0].text, "Name");
        assert_eq!(result.runs[2].text, "Z");
        let item = result
            .items
            .iter()
            .find(|i| {
                matches!(
                    i.paint,
                    Paint::Text {
                        run: 1,
                        color: Some(0xff0000ff),
                        ..
                    }
                )
            })
            .unwrap();
        assert_eq!(item.bounds.width, 48.);
        assert_eq!(
            item.clip,
            Some(Rect {
                x: x + 1.,
                y: y + 3.,
                width: 36.,
                height: 16.
            })
        );
        assert_eq!(result.hit_test(x + 37., y + 1.), Some(0));
        assert_eq!(result.hit_test(x + 39., y + 8.), None);
    }
}

#[test]
fn block_and_nested_controls_share_intrinsic_sizing() {
    for display in ["block", "inline-block", "flex", "grid"] {
        let source = format!(
            "<body style='margin:0;line-height:20px'><a href=go style='display:{display}'>\
            <input size=3 value=ab style='display:block;margin:2px;padding:1px'></a>"
        );
        let result = scene(&source, 100.);
        assert_eq!(result.runs.len(), 1, "{display}");
        assert_eq!(result.runs[0].x, 4., "{display}");
        assert_eq!(result.runs[0].width, 16.);
        assert!(
            result
                .items
                .iter()
                .any(|i| i.bounds.width == 28. && i.bounds.height == 20.),
            "{display}"
        );
    }
}

#[test]
fn hidden_controls_and_unlinked_buttons_create_no_actions() {
    let result = scene(
        "<body><a href=gone><input type=hidden style='display:block!important;background:red;width:20px;height:10px' value=skip>\
        <button hidden>skip</button><input style='display:contents' value=skip></a>\
        <button disabled>Stop</button>",
        320.,
    );
    assert!(result.links.is_empty());
    assert_eq!(result.runs.len(), 1);
    assert_eq!(result.runs[0].text, "Stop");
}

#[test]
fn cancellation_and_run_limits_fail_without_publishing_a_frame() {
    let mut painter = Painter::new().unwrap();
    let images = Images::default();
    let view = View {
        width: 80,
        height: 32,
        scale: 1.,
        scroll: 0.,
        focus: None,
    };
    for len in [4095, 4096, 4097] {
        let input = format!("<input type=password value='{}'>", "q".repeat(len));
        let doc = html::parse([input.as_bytes()], None).unwrap();
        let styles = css::compute(&doc, &|_| None);
        let result = styled::layout(&doc, &styles, 80., &painter.line_measure());
        assert!(result.runs.len() == 1 && result.runs[0].text == "•".repeat(len));
        if len > 4096 {
            assert!(matches!(
                painter.render(&result, &images, view),
                Err(PaintError::InvalidGeometry)
            ));
        } else {
            let mut visits = 0;
            let cancelled = painter.render_with_cancel(&result, &images, view, || {
                visits += 1;
                visits == 4
            });
            assert!(matches!(cancelled, Err(PaintError::Cancelled)));
            assert!(painter.render(&result, &images, view).is_ok());
        }
    }
}

#[test]
fn disabled_defaults_yield_to_author_ink_and_transparent_edges() {
    let base = "<body style='margin:0;line-height:20px'><a href=read>";
    let button = scene(&format!("{base}<button disabled>Hi</button>"), 100.);
    assert_eq!(button.items[0].paint, Paint::Fill { color: 0xe6eaeeff });
    assert_eq!(button.items[1].paint, Paint::Fill { color: 0xa0abb5ff });
    assert!(matches!(
        button.items[5].paint,
        Paint::Text {
            color: Some(0x646e78ff),
            ..
        }
    ));
    assert_eq!(button.runs[0].x, 8.);

    let bare = scene(
        &format!(
            "{base}<button disabled style='background:transparent;border:none;\
        color:red;width:64px;text-align:right'>Hi</button>"
        ),
        100.,
    );
    assert_eq!(bare.items.len(), 2);
    assert_eq!(bare.items[0].paint, Paint::Fill { color: 0 });
    assert_eq!(bare.runs[0].x, 41.);
    assert!(matches!(
        bare.items[1].paint,
        Paint::Text {
            color: Some(0xff0000ff),
            ..
        }
    ));
    assert_eq!(bare.hit_test(63., 10.), Some(0));
    assert_eq!(bare.hit_test(64., 10.), None);
}

#[test]
fn restyle_replaces_the_entire_control_without_moving_the_next_label() {
    let initial = "<body style='margin:0;line-height:20px'><input type=checkbox>Keep";
    let mut doc = html::parse([initial.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let id = *styles
        .keys()
        .find(|&&id| {
            matches!(
                &doc.get(id).unwrap().kind,
                html::NodeKind::Element { name, .. } if name == "input"
            )
        })
        .unwrap();
    let before = scene(initial, 100.);
    doc.set_attribute(id, "checked", "false").unwrap();
    let updated = css::compute(&doc, &|_| None);
    let after = styled::layout(&doc, &updated, 100., &|s, _| s.chars().count() as f64 * 8.);
    assert_eq!(before.runs, after.runs);
    assert!(after.items.len() > before.items.len());
    assert_eq!(
        after,
        scene(
            "<body style='margin:0;line-height:20px'><input type=checkbox checked>Keep",
            100.
        )
    );
}

#[test]
fn rich_labels_preserve_descendant_suppression_and_links() {
    let result = scene(
        "<button><b hidden>omit</b><a href=more>Details</a></button>",
        100.,
    );
    assert_eq!(result.links, ["more"]);
    assert_eq!(result.runs.len(), 1);
    assert_eq!(result.runs[0].text, "Details");
    assert_eq!(result.runs[0].link, Some(0));
}
