use super::*;
use crate::html::parse;

fn render(html: &str, width: f64) -> Scene {
    let doc = parse([html.as_bytes()], None).unwrap();
    layout(&doc, width, &|s, font| {
        s.chars().count() as f64 * font.size / 2.
    })
}

#[test]
fn metadata_and_hidden_descendants_never_generate_runs_or_targets() {
    let scene = render(
        "<head><title>x</title><style>y</style></head><body><script>z</script><a hidden href='bad'>hidden</a><custom>Visible</custom><template>also hidden</template>",
        800.,
    );
    assert_eq!(scene.runs.len(), 1);
    assert_eq!(scene.runs[0].text, "Visible");
    assert!(scene.links.is_empty());
}

#[test]
fn distinct_links_to_the_same_target_keep_their_indices() {
    let scene = render(
        "<a href='other'>First link</a><br><a href='other'>Second link</a>",
        800.,
    );
    assert_eq!(scene.links, ["other", "other"]);
    assert_eq!(scene.runs[0].link, Some(0));
    assert_eq!(scene.runs[1].link, Some(1));
    assert!(scene.runs[1].y > scene.runs[0].y);
}

#[test]
fn heading_and_inline_styles_do_not_affect_siblings() {
    let scene = render(
        "<h1>Heading</h1><p><b><em>Strong</em></b> text</p><pre>  hello</pre>",
        800.,
    );
    let fonts = scene.runs.iter().map(|run| run.font).collect::<Vec<_>>();
    assert!(fonts[0].size > fonts[2].size);
    assert!(fonts[1].bold && fonts[1].italic);
    assert_eq!(fonts[2], Font::default());
    assert!(fonts[3].is_monospace());
    assert_eq!(scene.runs[3].text, "  hello");
}

#[test]
fn ordered_and_unordered_markers_have_independent_counters() {
    let scene = render(
        "<ol><li>One<ul><li>Child</li></ul></li><li>Two</li></ol>",
        800.,
    );
    let text: Vec<_> = scene.runs.iter().map(|run| run.text.as_str()).collect();
    assert_eq!(text, ["1.", "One", "•", "Child", "2.", "Two"]);
    assert!(scene.runs[3].x > scene.runs[1].x);
    assert_eq!(scene.runs[1].x, scene.runs[5].x);
}

#[test]
fn first_duplicate_anchor_follows_reflow() {
    let html = "<p>One two three four five six seven eight nine ten.</p><h2 id='end'>End</h2><p id='end'>More</p>";
    let narrow = render(html, 160.);
    let wide = render(html, 1000.);
    assert!(narrow.anchors["end"] > wide.anchors["end"]);
    assert_eq!(
        wide.anchors["end"],
        wide.runs.iter().find(|run| run.text == "End").unwrap().y
    );
    assert_eq!(wide.runs[0].x, 160.);
}

#[test]
fn unbroken_styled_word_moves_as_one_unit_when_the_end_wraps() {
    // At nine points per glyph this column fits "one two thr", but not "one two three".
    let scene = render("<p>one two thr<em>ee</em></p>", 120.);
    assert_eq!(scene.runs[0].text, "one two");
    assert_eq!(scene.runs[1].text, "thr");
    assert_eq!(scene.runs[1].y, scene.runs[2].y);
    assert!(scene.runs.iter().all(|r| r.x + r.width <= 120.));
}

#[test]
fn punctuation_does_not_extend_a_link_past_the_column() {
    let scene = render("<p>one two <a href='a'>six</a>.</p>", 120.);
    let link = &scene.runs[1];
    assert!(link.y > scene.runs[0].y);
    assert_eq!(link.y, scene.runs[2].y);
    assert_eq!(scene.hit_test(link.x + link.width, link.y), None);
}
