//! Resets, rollback, bounds and generated boxes around the defaults.
use super::*;
use engine::css::{Display, Length, TextAlign, VerticalAlign};
use engine::html::NodeKind;

fn style(html: &str, id: &str) -> css::Computed {
    let doc = parse([html.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let (_, style) = styles
        .iter()
        .find(|(node, _)| {
            matches!(doc.get(**node).map(|n| &n.kind),
                Some(NodeKind::Element { attributes, .. }) if attributes.get("id").is_some_and(|v| v == id))
        })
        .unwrap();
    style.clone()
}

#[test]
fn rollback_returns_to_the_html_value_and_drops_attributes() {
    for word in ["revert", "revert-layer", "ReVeRt"] {
        let html = format!(
            "<style>#x{{padding:9px;text-align:right;vertical-align:top;box-sizing:content-box}}\
             #x{{padding:{word};text-align:{word};vertical-align:{word};box-sizing:{word}}}\
             #t{{box-sizing:content-box;box-sizing:{word}}}</style>\
             <table id=t cellpadding=5><tr><th id=x align=left valign=bottom>A</th></tr></table>"
        );
        let cell = style(&html, "x");
        assert_eq!(cell.padding().left, Length::Px(1.), "{word}");
        assert_eq!(cell.text_align(), TextAlign::Center);
        assert_eq!(cell.vertical_align(), VerticalAlign::Middle);
        assert_eq!(cell.box_sizing(), css::BoxSizing::ContentBox);
        assert_eq!(style(&html, "t").box_sizing(), css::BoxSizing::BorderBox);
    }
}

#[test]
fn table_model_rollback_and_unset_differ() {
    let page = |rule: &str| {
        format!(
            "{BASE}<style>main{{border-spacing:9px}}table{{{rule}}}</style>\
             <main><table cellspacing=5><tr><td>A</td></tr></table></main>"
        )
    };
    let x = |rule: &str| render(&page(rule), 320.).runs[0].x;
    // One pixel of cell padding follows each gap.
    assert_eq!(x(""), 6.);
    assert_eq!(x("border-spacing:revert"), 3.);
    assert_eq!(x("border-spacing:unset"), 10.);
    assert_eq!(x("border-spacing:initial"), 1.);
    assert_eq!(x("border-collapse:collapse"), 1.);
    assert_eq!(x("border-collapse:collapse;border-collapse:revert"), 6.);
}

#[test]
fn a_common_reset_removes_every_table_edge() {
    let html = format!(
        "{BASE}<style>*{{margin:0;padding:0;border:0;vertical-align:baseline}}\
         table{{border-collapse:collapse;border-spacing:0}}</style>\
         <table border=4 cellpadding=5><tr><td>A</td><td>B</td></tr></table>"
    );
    let scene = render(&html, 320.);
    let at: Vec<_> = scene.runs.iter().map(|r| (r.x, r.y)).collect();
    assert_eq!(at, [(0., 0.), (10., 0.)]);
    assert_eq!(scene.height, 20.);
}

#[test]
fn author_display_and_generated_boxes_win() {
    let html = "<style>body{margin:0}td{display:block}td::before{content:'x'}</style>\
        <table id=t><tr id=r><td id=d>A</td></tr></table>";
    assert_eq!(style(html, "t").display, Display::Table);
    assert_eq!(style(html, "r").display, Display::TableRow);
    assert_eq!(style(html, "d").display, Display::Block);
    let runs = render(html, 320.).runs;
    assert_eq!(runs.iter().map(|r| r.x).collect::<Vec<_>>(), [3., 13.]);
}

#[test]
fn zero_is_a_size_only_where_the_standard_reads_it() {
    let html = "<table id=t width=0 height=0><colgroup id=g width=9><col id=c width='0%'>\
        <tr id=r height=0><td id=d width=0 height=0>A</td></tr></table><hr id=h width=0>";
    let px = Length::Px(0.);
    let size = |id| {
        let style = style(html, id);
        (style.width(), style.height())
    };
    assert_eq!(size("t"), (Length::Auto, px));
    assert_eq!(size("g"), (Length::Auto, Length::Auto));
    assert_eq!(size("c"), (Length::Percent(0.), Length::Auto));
    assert_eq!(size("r"), (Length::Auto, px));
    assert_eq!(size("d"), (Length::Auto, Length::Auto));
    assert_eq!(size("h"), (px, Length::Auto));
}

#[test]
fn table_borders_take_the_text_color() {
    let html = "<!doctype html><div style='color:red'><table id=t border=2><tr><td id=d>A</td></tr></table>\
        <table id=u style='border:solid'><tr><td>A</td></tr></table></div>";
    for id in ["t", "d", "u"] {
        assert_eq!(style(html, id).border_color, 0xff0000ff, "{id}");
    }
}

#[test]
fn lists_inside_lists_lose_their_margin() {
    let html = "<!doctype html><dl id=a><dd><ul id=b><li><div><ol id=c></ol></div></ul></dl><ul id=d style='margin:3px'>\
        <li><dl id=e></dl><li><ul id=f style='margin-top:5px'></ul></ul>";
    let top = |id| style(html, id).margin().top;
    let bottom = |id| style(html, id).margin().bottom;
    assert_eq!(
        ["a", "b", "c", "d", "e", "f"].map(top),
        [16., 0., 0., 3., 0., 5.].map(Length::Px)
    );
    assert_eq!(["a", "b", "f"].map(bottom), [16., 0., 0.].map(Length::Px));
}

#[test]
fn a_rolled_back_margin_stays_zero_inside_a_list() {
    let html = "<!doctype html><ul id=a style='margin:9px;margin:revert'><li><ol id=b style='margin:9px;margin:revert'></ol></ul>";
    let edges = |id| {
        (
            style(html, id).margin().top,
            style(html, id).margin().bottom,
        )
    };
    assert_eq!(edges("a"), (Length::Px(16.), Length::Px(16.)));
    assert_eq!(edges("b"), (Length::Px(0.), Length::Px(0.)));
}

#[test]
fn a_form_between_table_parts_adds_no_cell() {
    let html = format!(
        "{BASE}<style>form{{display:block!important}}</style><table><form><tr><form><td>A</td></form><td>B</td></tr></form></table>"
    );
    let runs = render(&html, 320.).runs;
    assert_eq!(runs.iter().map(|r| r.x).collect::<Vec<_>>(), [3., 17.]);
}

#[test]
fn citations_and_insertions_have_their_styles() {
    let html =
        "<cite id=a>A</cite><dfn id=b>B</dfn><var id=c>C</var><tt id=d>D</tt><ins id=e>E</ins>";
    assert!(["a", "b", "c"].iter().all(|id| style(html, id).font.italic));
    assert!(style(html, "d").font.is_monospace() && style(html, "e").underline);
}

#[test]
fn rows_built_without_a_table_still_line_up() {
    // Markup cannot state this, since the parser drops loose table parts.
    let styles = "<style>x-r{display:table-row}x-c{display:table-cell;padding:1px}</style>";
    let doc = loose::document(&format!("{BASE}<x-tr><x-td>A</x-td><x-td>B</x-td></x-tr>"));
    let layout = |doc: &engine::html::Document| {
        styled::layout(doc, &css::compute(doc, &|_| None), 320., &|t, _| {
            t.len() as f64 * 10.
        })
    };
    let explicit = parse(
        [format!("{BASE}{styles}<x-r><x-c>A</x-c><x-c>B</x-c></x-r>").as_bytes()],
        None,
    )
    .unwrap();
    let at = |scene: Scene| scene.runs.iter().map(|r| (r.x, r.y)).collect::<Vec<_>>();
    assert_eq!(at(layout(&doc)), [(1., 1.), (13., 1.)]);
    assert_eq!(at(layout(&doc)), at(layout(&explicit)));
}

#[test]
fn hostile_numbers_stay_finite() {
    let huge = "9".repeat(4096);
    let html = format!(
        "{BASE}<table width={huge} height='{huge}.{huge}' cellpadding={huge} cellspacing={huge} border={huge} bgcolor=#{huge}>\
         <col width='{huge}%'><tr><td width=1.{huge} height={huge}>A</td></tr></table>"
    );
    let scene = render(&html, 320.);
    assert!(scene.height.is_finite());
    assert!(scene.items.iter().all(|i| {
        let b = i.bounds;
        [b.x, b.y, b.width, b.height].iter().all(|n| n.is_finite())
    }));
    let next = render(&format!("{BASE}<table><tr><td>A</td></tr></table>"), 320.);
    assert_eq!(next.runs[0].x, 3.);
}

#[test]
fn attributes_do_nothing_on_other_elements() {
    let html = "<div id=x width=50 height=50 border=4 bgcolor=red valign=top cellpadding=9>A</div>";
    let plain = style("<div id=x>A</div>", "x");
    assert_eq!(style(html, "x"), plain);
}
