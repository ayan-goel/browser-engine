use super::*;
use crate::image::Images;
use crate::paint::{PaintError, Painter, View};

fn rows(markup: &str, width: f64) -> Scene {
    render(
        &format!("<body style='margin:0;line-height:20px'>{markup}"),
        width,
    )
}

fn equivalent(input: &str, expected: &str) {
    for width in [29., 320.] {
        assert_eq!(
            rows(input, width),
            rows(expected, width),
            "{input} at {width}"
        );
    }
}

#[test]
fn outer_edges_remove_only_collapsible_neighbors_and_their_wraps() {
    equivalent(
        "A <b>\t </b><i hidden>X</i>\n<span style='white-space:discard-before'> B </span> C",
        "A<span> B </span> C",
    );
    equivalent(
        "A <span style='white-space:discard-after'> B </span><i> \t</i>\n C",
        "A <span> B </span>C",
    );
    let scene = rows(
        "A <a href=x style='white-space:discard-after discard-before'>B</a> C",
        29.,
    );
    assert_eq!(scene.height, 20.);
    assert_eq!(scene.link_bounds(0).unwrap().x, 10.);
    assert_eq!(scene.hit_test(9., 5.), None);
    assert_eq!(scene.hit_test(10., 5.), Some(0));
    assert_eq!(scene.hit_test(20., 5.), None);
    assert_eq!(scene.runs.last().unwrap().x, 20.);
}

#[test]
fn outer_edges_stop_at_preserved_spaces_tabs_and_forced_breaks() {
    equivalent(
        "<span style='white-space:pre'>A \t</span> <b style='white-space:discard-before discard-after'>B</b> <i style='white-space:pre-wrap'> \tC</i>",
        "<span style='white-space:pre'>A \t</span><b>B</b><i style='white-space:pre-wrap'> \tC</i>",
    );
    equivalent(
        "<i style='white-space:pre-line'>A\n </i><b style='white-space:discard-before discard-after'>B</b><i style='white-space:pre-line'> \nC</i>",
        "<i style='white-space:pre-line'>A\n</i><b>B</b><i style='white-space:pre-line'>\nC</i>",
    );
}

#[test]
fn inline_inner_crosses_nested_edges_without_leaking_or_becoming_inherited() {
    equivalent(
        "L <a href=x style='white-space:preserve nowrap discard-inner;padding:0 2px'>\t<b> \nA </b><i> B \n</i> \t</a> R",
        "L <a href=x style='white-space:pre;padding:0 2px'><b>A </b><i> B</i></a> R",
    );
    equivalent(
        "A <span style='white-space:discard-inner'> <i> </i></span> B",
        "A <span></span> B",
    );
    equivalent(
        "A<a href=x style='white-space:preserve discard-inner'>\t \n </a>B",
        "AB",
    );
    equivalent(
        "A<span style='white-space:preserve discard-inner'> \u{a0} \tX \u{2003} </span>B",
        "A<span style='white-space:pre-wrap'>\u{a0} \tX \u{2003}</span>B",
    );
}

#[test]
fn block_inner_preserves_content_line_indentation_and_interior_breaks() {
    equivalent(
        "<div style='white-space:preserve nowrap discard-inner'> \n<i>\t\r\n </i>\tA\r\n\nB  <b> \r\t</b>\n </div>",
        "<div style='white-space:pre'><i> </i>\tA\n\nB  <b> </b></div>",
    );
    for content in [" \tA \t", "   ", "\n\t A \n", " \t\n \t\n  "] {
        let expected = match content {
            "\n\t A \n" => "\t A ",
            " \t\n \t\n  " => "",
            _ => content,
        };
        equivalent(
            &format!("<div style='white-space:preserve discard-inner'>{content}</div>"),
            &format!("<div style='white-space:pre-wrap'>{expected}</div>"),
        );
    }
}

#[test]
fn boundaries_keep_breaks_images_and_child_blocks_but_ignore_boxless_edges() {
    equivalent(
        "<span style='white-space:preserve nowrap discard-inner'>  <br> X <br>  </span>",
        "<span style='white-space:pre'><br> X <br></span>",
    );
    equivalent(
        "<span style='white-space:preserve discard-inner'> <img width=10 height=10> X <img width=10 height=10> </span>",
        "<span style='white-space:pre-wrap'><img width=10 height=10> X <img width=10 height=10></span>",
    );
    equivalent(
        "<div style='white-space:preserve nowrap discard-inner'>\n <div>\nA\n</div> \n</div>",
        "<div style='white-space:pre'> <div>\nA\n</div> </div>",
    );
    equivalent(
        "A <span style='display:contents;white-space:preserve discard-before discard-inner'> B </span>C",
        "A <span style='display:contents;white-space:pre-wrap'> B </span>C",
    );
}

#[test]
fn trimming_precedes_run_limits_and_replay_still_cancels() {
    let mut painter = Painter::new().unwrap();
    let images = Images::default();
    let view = View {
        width: 80,
        height: 80,
        scale: 1.,
        scroll: 0.,
        focus: None,
    };
    let spaces = "\t\n ".repeat(10_000);
    for length in [4095, 4096, 4097] {
        let html = format!(
            "<span style='white-space:preserve nowrap discard-inner'>{spaces}{}{spaces}</span>",
            "A".repeat(length)
        );
        let doc = parse([html.as_bytes()], None).unwrap();
        let styles = crate::css::compute(&doc, &|_| None);
        let scene = layout(&doc, &styles, 80., &|s, f| painter.measure(s, f));
        assert_eq!(scene.runs.len(), 1);
        assert_eq!(scene.runs[0].text.len(), length);
        let frame = painter.render(&scene, &images, view);
        if length == 4097 {
            assert_eq!(frame.err(), Some(PaintError::InvalidGeometry));
        } else {
            assert!(frame.unwrap().iter().any(|&v| v != 255));
            assert_eq!(
                painter
                    .render_with_cancel(&scene, &images, view, || true)
                    .err(),
                Some(PaintError::Cancelled)
            );
        }
    }
}

#[test]
fn nested_rules_and_boxless_descendants_keep_the_outer_scope() {
    equivalent(
        "<span style='white-space:preserve nowrap discard-inner'>\n\
         <i style='white-space-trim:inherit'> </i>  <b style='display:contents'> X \t</b>\
         <span style='white-space-trim:discard-inner'> </span>  </span> Y",
        "<span style='white-space:pre'><b style='display:contents'>X</b></span> Y",
    );
    equivalent(
        "<div style='white-space:pre-line;white-space-trim:discard-inner'>\n\n  A \n\n B\n \n</div>",
        "<div style='white-space:pre-line'>A\n\nB</div>",
    );
    equivalent(
        "<span style='white-space:pre'>A <i style='white-space-trim:discard-inner'> \t</i> B</span>",
        "<span style='white-space:pre'>A  B</span>",
    );
}

#[test]
fn a_later_break_retires_whole_nodes_but_no_content_line_spaces() {
    let inner = "<i> \t</i>".repeat(1000);
    let page = format!(
        "<div style='white-space:preserve nowrap discard-inner'>{inner}<!--x-->\n  X  \n{inner}</div>"
    );
    equivalent(&page, "<div style='white-space:pre'>  X  </div>");
}
