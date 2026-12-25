//! The same markup without a document type, against standards markup that
//! writes each quirk out.
use super::*;

const SHEET: &str =
    "<style>body{margin:0}td{background:lime;padding:0}table{border-spacing:0}</style>";

const CASES: [Case; 14] = [
    (
        "table in a paragraph",
        "<p style='background:aqua'>A<table><td>B</table>",
        "<div style='background:aqua;margin-bottom:16px'>A<table><tr><td>B</td></tr></table></div>",
    ),
    (
        "table text",
        "<div style='font:italic bold 30px serif;line-height:50px;text-align:right'><table><td>A</table></div>",
        "<table><tr><td>A</td></tr></table>",
    ),
    (
        "table underline and spaces",
        "<u><table style='white-space:pre;white-space:revert'><td>A</table></u>",
        "<table><tr><td>A</td></tr></table>",
    ),
    (
        "table color",
        "<body style='color:red'><div style='color:blue'>A<table><td>B</table></div>",
        "<div style='color:blue'>A</div><table style='color:red'><tr><td>B</td></tr></table>",
    ),
    (
        "color without a hash",
        "<div style='color:ff0000;background-color:123'>A</div><p style='margin:0;background-color:00ff00'>B",
        "<div style='color:#ff0000;background-color:#000123'>A</div><p style='margin:0;background-color:#00ff00'>B",
    ),
    (
        "length without a unit",
        "<div style='width:60;height:30.5;margin:5 10;background:aqua'>A</div>",
        "<div style='width:60px;height:30.5px;margin:5px 10px;background:aqua'>A</div>",
    ),
    (
        "only where the Standard allows it",
        "<div style='background:ff0000;line-height:2;border:3 solid red;color:red'>A</div>",
        "<div style='line-height:2;color:red'>A</div>",
    ),
    (
        "first margin in the body",
        "<!--a--> <h1>A</h1><h1>B</h1>",
        "<h1 style='margin-top:0'>A</h1><h1>B</h1>",
    ),
    (
        "margins in a cell",
        "<table><td><p>A<p>B<td><ul><li>C</ul></table>",
        "<table><tr><td><p style='margin-top:0'>A</p><p style='margin-bottom:0'>B</p></td><td><ul style='margin-top:0'><li>C</li></ul></td></tr></table>",
    ),
    (
        "blank paragraph in a cell",
        "<table><td>A<p></p></table>",
        "<table><tr><td>A</td></tr></table>",
    ),
    (
        "form",
        "<form>A</form>B",
        "<form style='margin-bottom:1em'>A</form>B",
    ),
    (
        "image alone in a cell",
        "<table><td><a href=x><img src=a></a><tr><td>A</table>",
        "<table><tr><td><a href=x><img src=a style='display:block'></a></td></tr><tr><td>A</td></tr></table>",
    ),
    (
        "image beside text",
        "<table><td><img src=a>A</table>",
        "<table><tr><td><img src=a>A</td></tr></table>",
    ),
    (
        "drawing alone on a line",
        "<div style='background:aqua'><svg width=9 height=7></svg></div>A",
        "<div style='background:aqua;height:7px'></div>A",
    ),
];

#[test]
fn quirk_pairs() {
    let plain = format!("<!doctype html>{SHEET}");
    check(&CASES, (SHEET, &plain));
}

#[test]
fn standards_pages_keep_none_of_them() {
    for &(name, source, reference) in &CASES {
        if ["only where the Standard allows it", "image beside text"].contains(&name) {
            continue;
        }
        let plain = format!("<!doctype html>{SHEET}");
        let strict = observe(&format!("{plain}{source}"), 240);
        assert!(
            strict != observe(&format!("{plain}{reference}"), 240),
            "{name}"
        );
    }
}

#[test]
fn limited_quirks_change_only_line_heights() {
    const LIMITED: &str = "<!doctype html public '-//W3C//DTD XHTML 1.0 Transitional//EN' 'x'>";
    let height = |kind: &str, body: &str| {
        render(
            &format!("{kind}<style>body{{margin:0}}</style>{body}"),
            240.,
        )
        .height
    };
    let picture = "<div><img src=a></div>";
    assert_eq!(height(LIMITED, picture), 10.);
    assert_eq!(height("", picture), 10.);
    assert_eq!(height("<!doctype html>", picture), 19.2);
    let unitless = "<div style='height:50'></div>";
    assert_eq!(height(LIMITED, unitless), 0.);
    assert_eq!(height("", unitless), 50.);
}
