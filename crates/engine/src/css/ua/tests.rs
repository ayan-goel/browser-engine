use super::{color::legacy, hints};
use crate::css::{self, tests::style};

#[test]
fn legacy_colors_follow_the_html_digits() {
    for (text, expected) in [
        ("red", Some(0xff0000ff)),
        (" ReD ", Some(0xff0000ff)),
        ("#fc0", Some(0xffcc00ff)),
        ("fc0", Some(0x0f0c00ff)),
        ("#ffcc00", Some(0xffcc00ff)),
        ("ffcc00", Some(0xffcc00ff)),
        ("#ffcc0", Some(0xffcc00ff)),
        ("#fcg", Some(0x0f0c00ff)),
        ("#123456789abc", Some(0x12569aff)),
        ("#000000001000000002000000003", Some(0x010203ff)),
        ("#", Some(0x000000ff)),
        ("  ", Some(0x000000ff)),
        ("0é", Some(0x000000ff)),
        ("", None),
        ("transparent", None),
        // The engine lacks this name, so no color is better than a wrong one.
        ("lightblue", None),
        ("currentcolor", None),
    ] {
        assert_eq!(legacy(text), expected, "{text:?}");
    }
    let long = "f".repeat(1 << 16);
    assert_eq!(legacy(&long), Some(0xffffffff));
}

#[test]
fn numbers_follow_the_html_parsers() {
    use css::units::Measure::*;
    for (text, expected) in [
        ("7", Some(7.)),
        (" \t+7px", Some(7.)),
        ("-0", Some(0.)),
        ("-7", None),
        ("", None),
        ("px", None),
        ("99999999999999999999", Some(16_777_216.)),
    ] {
        assert_eq!(hints::integer(text), expected, "{text:?}");
    }
    for (text, expected) in [
        ("7", Some(7.)),
        ("7.5em", Some(7.5)),
        ("7.", Some(7.)),
        // Callers decide where zero counts, since only cells and tables
        // ignore it.
        ("0", Some(0.)),
        ("0.0", Some(0.)),
        ("+7", None),
        (".5", None),
        ("-7", None),
    ] {
        let actual = hints::dimension(text).map(|v| match v {
            Px(n) => n,
            _ => panic!("{text:?}"),
        });
        assert_eq!(actual, expected, "{text:?}");
    }
    assert!(matches!(hints::dimension(" 12.25%"), Some(Percent(n)) if n == 12.25));
}

#[test]
fn ordinary_elements_gain_no_storage() {
    // Only a table's inherited spacing needs the optional extension. Rows,
    // cells and the inline defaults stay within the plain model.
    let html = "<table><tbody id=g><tr id=r><td id=d bgcolor=red align=right valign=top width=9>\
        <mark id=m>a</mark></td><th id=h>b</th></tr></tbody></table><fieldset id=f></fieldset>";
    for id in ["g", "r", "d", "h", "m", "f"] {
        let style = style(html, id);
        assert!(style.effects().is_none(), "{id}");
        assert!(style.table().is_none(), "{id}");
    }
}
