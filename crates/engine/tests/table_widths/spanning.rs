//! Spanning cells with length, percentage and unconstrained columns.
use super::render;

#[test]
fn wrapping_headings_respect_declared_lengths() {
    let words = "a a ".repeat(16);
    let page = |second: &str, heading: &str, width: &str| {
        let markup = format!(
            "<table style='width:400px'><tr><td width=60>a<td width={second}>b<td>c\
             <tr><td colspan=2 {width}>{heading}<td>d</table>"
        );
        let scene = render(&markup, 600.);
        let at = |word| scene.runs.iter().find(|r| r.text == word).unwrap().x;
        (at("b"), at("c"))
    };
    // Chrome keeps the 60 px column when the heading can wrap, even if
    // every covered column has a declared length or percentage.
    assert_eq!(page("10%", &words, ""), (60., 100.));
    assert_eq!(page("60", &words, ""), (60., 120.));
    // A declared span and a genuinely unbreakable box still need space.
    assert_eq!(page("10%", "a", "width=300"), (270., 310.));
    let block = "<div style='width:300px'></div>";
    assert_eq!(page("10%", block, ""), (270., 310.));
}

#[test]
fn only_sized_empty_tracks_take_space_in_automatic_layout() {
    let position = |columns: &str, span: usize| {
        let markup = format!(
            "<table style='width:400px;border-spacing:4px'>{columns}\
             <tr><td colspan={span}>a<td><a href=next>b</a></table>"
        );
        let scene = render(&markup, 600.);
        let rect = scene.link_bounds(0).unwrap();
        assert_eq!(scene.hit_test(rect.x + 1., rect.y + 1.), Some(0));
        rect.x
    };
    let plain = position("", 1);
    assert_eq!(position("<col><col><col>", 1), plain);
    assert_eq!(position("<col><col><col>", 2), plain);
    assert_eq!(position("<col><col style='width:0px'><col>", 2), plain);
    assert_eq!(position("<col width=25%><col><col>", 2), 105.);
    assert_eq!(position("<col><col width=50><col>", 2), 62.);
    assert_eq!(position("<col><col><col width=50%>", 2), 202.);
    assert_eq!(
        position("<colgroup style='width:40px'><col><col><col></colgroup>", 2),
        268.
    );
}

#[test]
fn equal_spans_settle_in_column_order() {
    let left = "<tr><td colspan=3 width=100%>c<td width=60>d";
    let right = "<tr><td>a word<td colspan=3 width=150>b some more words here";
    for rows in [[left, right], [right, left]] {
        let scene = render(&format!("<table>{}</table>", rows.join("")), 600.);
        let at = |word| {
            scene
                .runs
                .iter()
                .find(|r| r.text.starts_with(word))
                .unwrap()
                .x
        };
        // The 100% span takes all space except the last column's longest
        // word. The two spans share an otherwise empty middle column.
        assert_eq!(at("b"), at("d"));
        assert!((at("b") - 560.890625).abs() < 0.01);
    }
}

#[test]
fn percentage_shares_use_the_width_of_each_spanning_cell() {
    let markup = format!(
        "<table width=600><tr><td width=60>a<td width=10%>b<td width=60>c<td>d\
         <tr><td colspan=2>{}<td>f<td>g<tr><td colspan=3 width=150>h<td>i</table>",
        "a a ".repeat(16)
    );
    let scene = render(&markup, 600.);
    let at = |word| scene.runs.iter().find(|r| r.text == word).unwrap().x;
    // The 150 px span gives 15 px to the percentage and 67.5 to each
    // length. The final 600 px table gives the percentage 60 px.
    assert_eq!((at("b"), at("c"), at("d")), (67.5, 127.5, 195.));
}

#[test]
fn zero_percentage_shares_do_not_take_flexible_surplus() {
    let left = |row| {
        let scene = render(&format!("<table width=400><tr>{row}</table>"), 600.);
        scene.runs.iter().find(|r| r.text == "b").unwrap().x
    };
    // Only the first column has content outside the heading. Its share
    // consumes all 10%, leaving zero for the intervening column.
    assert_eq!(
        left("<td colspan=2 width=10%>a<td width=20>b<tr><td>c<td colspan=2>d"),
        40.
    );
    assert_eq!(
        left("<td colspan=2 width=10%>a<td width=40%>b<tr><td>c<td colspan=2>d"),
        80.
    );
    let minimum = left("<td style='width:0%'>a<td width=20>b");
    assert!((minimum - 7.1015625).abs() < 0.01);
    assert_eq!(left("<td>a<td width=20>b"), 380.);
}

#[test]
fn flexible_heading_content_precedes_percentage_resolution() {
    for percent in [25, 50] {
        let page = format!(
            "<table><colgroup><col width={percent}%><col width=60></colgroup>\
             <tr><td colspan=2>w1 some more words here<tr><td>w2 word<td>w3 some more words here</table>"
        );
        let scene = render(&page, 600.);
        let first = scene
            .runs
            .iter()
            .find(|r| r.text.starts_with("w3"))
            .unwrap();
        // Both percentages require the same 168.84 px heading less the
        // 60 px column, within one Chrome layout unit.
        assert!((first.x - 108.84375).abs() < 1. / 64., "{}", first.x);
    }
}

#[test]
fn flexible_space_goes_to_the_unsized_column_first() {
    let scene = render(
        "<table style='border-spacing:3px'><tr><td>w1<td>w2<td>w3 some more words here\
         <tr><td colspan=2>w4 some more words here<td>w5 some more words here\
         <tr><td width=10%>w6<td>w7<td>w8</table>",
        600.,
    );
    let second = scene.runs.iter().find(|r| r.text == "w2").unwrap();
    assert!((second.x - 41.0078125).abs() < 1. / 64., "{}", second.x);
}
