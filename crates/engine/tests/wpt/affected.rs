use engine::{
    css::{self, Display, Float},
    html::{self, NodeKind},
};

// Translate the complete body of test_display_affected at the pinned source.
// One mutable target per caller preserves replacement and removal semantics.
pub(super) fn group(property: &str, value: &str) {
    let side = match (property, value) {
        ("position", "absolute" | "fixed") => Float::None,
        ("float", "left") => Float::Left,
        ("float", "right") => Float::Right,
        _ => panic!("unreviewed display caller"),
    };
    let source = include_bytes!("../../../../tests/wpt/display-computed.html");
    let mut doc = html::parse([source.as_slice()], None).unwrap();
    let compute = |doc: &html::Document| css::compute(doc, &|_| panic!("unexpected sheet"));
    let id = compute(&doc)
        .into_keys()
        .find(|&id| {
            matches!(&doc.get(id).unwrap().kind, NodeKind::Element { attributes, .. }
            if attributes.get("id").is_some_and(|id| id == "target"))
        })
        .unwrap();
    let initial = compute(&doc).remove(&id).unwrap();
    let mut check = |style: &str, expected, float| {
        doc.set_attribute(id, "style", style).unwrap();
        let map = compute(&doc);
        let result = &map[&id];
        if style.is_empty() {
            assert_eq!(result, &initial);
        } else if !style.contains("display:") {
            assert_ne!(result, &initial);
        }
        assert_eq!(
            (result.display, result.float()),
            (expected, float),
            "{style}"
        );
    };
    check("", Display::Block, Float::None);
    check(&format!("{property}:{value}"), Display::Block, side);
    for (display, expected) in [
        ("inline-table", Display::Table),
        ("inline", Display::Block),
        ("table-row-group", Display::Block),
        ("table-column", Display::Block),
        ("table-column-group", Display::Block),
        ("table-header-group", Display::Block),
        ("table-footer-group", Display::Block),
        ("table-row", Display::Block),
        ("table-cell", Display::Block),
        ("table-caption", Display::Block),
        ("ruby-base", Display::Block),
        ("ruby-text", Display::Block),
        ("inline-block", Display::Block),
        ("inline-flex", Display::Flex),
        ("inline-grid", Display::Grid),
        ("list-item", Display::ListItem),
        ("contents", Display::Contents),
    ] {
        check(
            &format!("{property}:{value};display:{display}"),
            expected,
            side,
        );
    }
    check("display:contents", Display::Contents, Float::None);
    check("", Display::Block, Float::None);
    check("display:inline", Display::Inline, Float::None);
}
