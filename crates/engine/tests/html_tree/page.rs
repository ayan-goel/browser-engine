//! A whole page written the way older pages are, with explicit positions.
use super::*;

#[test]
fn an_old_style_page_matches_its_closed_form() {
    let old = "<!DOCTYPE html><html><title>Old</title><body bgcolor=white>\
        <table width=100% border=0><tr><td width=30><ul><li><a href=a>A</a><li><a href=b>B</a></ul>\
        <td valign=top><h1>News<p>One <b>two<p>three</b> four<table border><tr><th>K<th>V<tr><td>1<td>2</table>\
        <tr><td colspan=2><center><small>end</table>";
    let closed = "<!DOCTYPE html><html><head><title>Old</title></head><body bgcolor=white>\
        <table width=100% border=0><tbody><tr><td width=30><ul><li><a href=a>A</a></li><li><a href=b>B</a></li></ul></td>\
        <td valign=top><h1>News<p>One <b>two</b></p><p><b>three</b> four</p>\
        <table border><tbody><tr><th>K</th><th>V</th></tr><tr><td>1</td><td>2</td></tr></tbody></table></h1></td></tr>\
        <tr><td colspan=2><center><small>end</small></center></td></tr></tbody></table></body></html>";
    for width in [320, 640, 900] {
        assert!(observe(old, width) == observe(closed, width), "{width}");
    }
}

#[test]
fn later_cells_sit_beside_the_first() {
    let html = "<!doctype html><style>body{margin:0;line-height:20px}</style><table><tr><td>A<td>B<tr><td>C<td>D</table>";
    let scene = render(html, 320.);
    let at: Vec<_> = scene.runs.iter().map(|r| (r.x, r.y)).collect();
    // Spacing of 2 px and padding of 1 px surround cells of 10 by 20 px.
    assert_eq!(at, [(3., 3.), (17., 3.), (3., 27.), (17., 27.)]);
}

#[test]
fn a_long_page_without_end_tags_fits_the_limits() {
    let row = "<tr><td>name<td><font color=red>value<td><p>text<p>more";
    let html = format!("<table>{}</table>", row.repeat(3000));
    let scene = render(&html, 640.);
    assert_eq!(scene.runs.len(), 4 * 3000);
}
