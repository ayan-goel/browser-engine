//! Links, targets and nested content move with an aligned cell.
use super::*;

#[test]
fn links_targets_and_clips_follow_the_contents() {
    let scene = render(
        "<table><tr><td class=h></td><td class=b id=cell><a href=x id=go>A</a>\
         <div style='overflow:hidden;height:10px;width:10px'><a href=y>B</a></div></td></tr></table>",
        320.,
    );
    // The cell box stays at the row top. Its 30 px of contents end at 60.
    assert_eq!(scene.anchors["cell"], 0.);
    assert_eq!(scene.anchors["go"], 30.);
    assert_eq!(scene.hit_test(5., 29.5), None);
    assert_eq!(scene.hit_test(5., 30.), Some(0));
    assert_eq!(scene.hit_test(5., 59.5), Some(1));
    assert_eq!(scene.hit_test(5., 60.), None);
    assert_eq!(scene.height, 60.);
}

#[test]
fn positioned_and_nested_content_shift_once() {
    let scene = render(
        "<table><tr><td class=h></td><td class=m><table><tr><td style='height:40px'></td>\
         <td class=b>N</td></tr></table><p style='position:absolute;margin:0'>P</p></td></tr></table>",
        320.,
    );
    let at = |text: &str| scene.runs.iter().find(|r| r.text == text).unwrap().y;
    assert_eq!(at("N"), 10. + 20.);
    assert_eq!(at("P"), 10. + 40.);
}

#[test]
fn inline_tables_export_the_aligned_first_row() {
    let page = |class: &str| {
        render(
            &format!(
                "X<span style='display:inline-table'><x-td class='{class}' style='padding-top:15px'>A</x-td>\
                 <x-td class='{class}'>B</x-td></span>"
            ),
            320.,
        )
    };
    let scene = page("l");
    let y = |text: &str| scene.runs.iter().find(|r| r.text == text).unwrap().y;
    assert_eq!((y("X"), y("A"), y("B")), (15., 15., 15.));
}

#[test]
fn reflow_keeps_alignment_at_both_widths() {
    let source = "<table style='width:100%'><tr><td class=b>A</td><td>BB BB BB</td></tr></table>";
    assert_eq!(render(source, 45.).runs[0].y, 40.);
    assert_eq!(render(source, 320.).runs[0].y, 0.);
}
