//! Dropdowns, lists, text boxes and hints. Text advances eight pixels per
//! character here, so every size follows from the markup alone.
use engine::{
    css, html,
    layout::{Paint, Rect, Scene},
    styled,
};

const BASE: &str = "<!doctype html><body style='margin:0;font:16px/20px serif'>";

fn scene(body: &str) -> Scene {
    let source = format!("{BASE}{body}");
    let doc = html::parse([source.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    styled::layout(&doc, &styles, 600., &|s, _| s.chars().count() as f64 * 8.)
}

/// The text of a control and the color it is painted in. The arrow counts
/// as part of the control and not as text.
fn inks(scene: &Scene) -> Vec<(&str, u32)> {
    let runs = scene.items.iter().filter_map(|item| match item.paint {
        Paint::Text { run, color, .. } => Some((&scene.runs[run], color.unwrap())),
        _ => None,
    });
    runs.filter(|(run, _)| !run.generated())
        .map(|(run, color)| (run.text.as_str(), color))
        .collect()
}

fn size(body: &str) -> (f64, f64) {
    let scene = scene(&format!("<a href=x>{body}</a>"));
    let Rect { width, height, .. } = scene.link_bounds(0).unwrap();
    (width, height)
}

#[test]
fn a_closed_choice_shows_one_option_and_fits_the_widest() {
    let shown = |options: &str| {
        let scene = scene(&format!("<select>{options}</select>"));
        inks(&scene).first().map(|ink| ink.0.to_owned())
    };
    for (options, expected) in [
        ("<option>one<option>two", Some("one")),
        ("<option>one<option selected>two", Some("two")),
        ("<option selected>one<option selected>two", Some("two")),
        ("<option disabled>one<option>two", Some("two")),
        (
            "<optgroup disabled><option>one</optgroup><option>two",
            Some("two"),
        ),
        ("<optgroup label=g><option> a \n b </optgroup>", Some("a b")),
        ("<option label=short>long text", Some("short")),
        ("<option label=''>own", Some("own")),
        ("<option disabled>one", None),
        ("", None),
    ] {
        assert_eq!(shown(options).as_deref(), expected, "{options}");
    }
    // Five letters, 16 px for the arrow, then 4 px of padding and one of
    // border on each side. A line of 16 px has 1 px of each around it.
    assert_eq!(size("<select><option>a<option>three</select>"), (66., 20.));
    assert_eq!(size("<select style='width:100px'></select>"), (100., 20.));
}

#[test]
fn a_list_shows_its_rows_and_marks_what_is_chosen() {
    let options = "<option>a<option selected>b<option disabled>c<option>d<option>e";
    let list = scene(&format!("<select multiple size=3>{options}</select>"));
    assert_eq!(
        inks(&list),
        [("a", 0x000000ff), ("b", 0x000000ff), ("c", 0x757575ff)]
    );
    let shade = Paint::Fill { color: 0xced4daff };
    let shaded: Vec<_> = list.items.iter().filter(|i| i.paint == shade).collect();
    assert_eq!(shaded.len(), 1);
    assert_eq!(shaded[0].bounds.y, list.runs[1].y);
    // Three rows of 16 px between two borders, or four without a size.
    let height = |attrs: &str| size(&format!("<select {attrs}>{options}</select>")).1;
    assert_eq!((height("size=3"), height("multiple")), (50., 66.));
    assert_eq!((height("multiple size=1"), height("size=1")), (18., 20.));
    // Sizes out of range fall back to the usual ones.
    assert_eq!((height("size=0"), height("size=x")), (20., 20.));
}

#[test]
fn a_text_box_keeps_its_lines_and_cuts_what_does_not_fit() {
    let boxed = scene("<textarea cols=5 rows=2>ab\n  cd efgh ij</textarea>after");
    let runs: Vec<_> = inks(&boxed).iter().map(|ink| ink.0).collect();
    assert_eq!(runs, ["ab", "  cd ", "after"]);
    // 40 px of columns with 2 px of padding and 1 px of border, two lines of
    // the 13.33 px code face, and nothing outside of them.
    assert_eq!(size("<textarea cols=5></textarea>"), (46., 36.));
    let clip = boxed.items.iter().find_map(|item| item.clip).unwrap();
    assert_eq!((clip.x, clip.width, clip.height), (3., 40., 30.));
    // The lower border stands on the baseline of the line.
    let line = 20. - 4.6015625;
    assert_eq!(boxed.height, 36. + 20. - line);
}

#[test]
fn hints_show_only_while_a_field_is_empty() {
    for (body, expected) in [
        ("<input placeholder=hint>", ("hint", 0x757575ff)),
        ("<input placeholder=hint value=''>", ("hint", 0x757575ff)),
        ("<input placeholder=hint value=own>", ("own", 0x000000ff)),
        ("<input type=email placeholder=hint>", ("hint", 0x757575ff)),
        (
            "<textarea placeholder=hint></textarea>",
            ("hint", 0x757575ff),
        ),
        (
            "<textarea placeholder=hint>own</textarea>",
            ("own", 0x000000ff),
        ),
        ("<input type=reset>", ("Reset", 0x000000ff)),
    ] {
        assert_eq!(inks(&scene(body)), [expected], "{body}");
    }
    // A password field never states even its hint, and an unreviewed kind
    // of field shows nothing at all.
    assert!(inks(&scene("<input type=password placeholder=hint>")).is_empty());
    assert!(inks(&scene("<input type=file value=secret>")).is_empty());
}

#[test]
fn author_rules_and_every_layout_mode_reach_the_new_boxes() {
    let select = "<select style='width:200px;padding:9px;border:0'><option>a</select>";
    let area = "<textarea style='width:200px;height:50px;padding:0;border:0'></textarea>";
    assert_eq!((size(select), size(area)), ((200., 34.), (200., 50.)));
    for display in ["block", "flex", "grid", "table-cell"] {
        let page = format!("<div style='display:{display}'>{select}{area}</div>after");
        let scene = scene(&page);
        assert_eq!(inks(&scene)[0].0, "a", "{display}");
        assert_eq!(scene.runs.last().unwrap().text, "after");
    }
    // Options and text never reach the page as ordinary content.
    let hidden = scene("<select hidden><option>a</select><textarea hidden>b</textarea>c");
    assert_eq!(inks(&hidden), [("c", 0x000000ff)]);
}

#[test]
fn a_long_list_of_options_stays_linear() {
    let options = "<option>abc".repeat(3000);
    let calls = std::cell::Cell::new(0);
    let source = format!("{BASE}<select>{options}</select>");
    let doc = html::parse([source.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    styled::layout(&doc, &styles, 600., &|s, _| {
        calls.set(calls.get() + 1);
        s.len() as f64 * 8.
    });
    assert!(calls.get() < 4 * 3000, "{}", calls.get());
}

#[test]
fn both_layout_and_paint_use_the_same_limits() {
    let select = |attrs: &str| size(&format!("<select {attrs}><option>a</select>"));
    assert_eq!(select("size=255").1, 4082.);
    assert_eq!(select("size=256").1, 4098.);
    assert_eq!(select("size=257"), select(""));
    assert_eq!(select("multiple size=257"), select("multiple"));
    let area = |n| size(&format!("<textarea rows={n} cols={n}></textarea>"));
    assert_eq!(area(999), (7998., 14991.));
    assert_eq!(area(1000), (8006., 15006.));
    assert_eq!(area(1001), (166., 36.));
}

#[test]
fn clipped_lines_do_not_leak_into_text_or_links() {
    let page = scene("<a href=x><textarea rows=1>visible\nhidden</textarea></a>after");
    let runs: Vec<_> = page.runs.iter().map(|r| r.text.as_str()).collect();
    assert_eq!(runs, ["visible", "after"]);
    assert_eq!(page.link_bounds(0).unwrap().height, 21.);
}

#[test]
fn only_multiple_lists_can_show_two_selected_rows() {
    let count = |attrs: &str| {
        let list = scene(&format!(
            "<select size=2 {attrs}><option selected>a<option selected>b</select>"
        ));
        let shade = Paint::Fill { color: 0xced4daff };
        let rows: Vec<_> = list.items.iter().filter(|i| i.paint == shade).collect();
        assert_eq!(rows.last().unwrap().bounds.y, list.runs[1].y);
        rows.len()
    };
    assert_eq!((count(""), count("multiple")), (1, 2));
}

#[test]
fn both_forms_of_select_include_padding_in_declared_width() {
    for attrs in ["", "size=2", "multiple"] {
        let body = format!("<select {attrs} style='width:90px'><option>a</select>");
        assert_eq!(size(&body).0, 90.);
    }
}
