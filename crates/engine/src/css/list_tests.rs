use super::{Display, ListStyleType, declaration::declarations, tests::style};

#[test]
fn only_complete_block_flow_list_identifiers_override_prior_values() {
    for value in [
        r"\6c ist-item",
        "FLOW/**/List-ItEm/**/block",
        r"list\2d item BLock f\low",
    ] {
        let html = format!("<div id=x style='display:none;display:{value}'>");
        assert_eq!(style(&html, "x").display, Display::ListItem, "{value}");
    }
    for value in [
        "list-item inline",
        "list-item run-in",
        "list-item flow-root",
        "list-item block block",
        "list-item block flow list-item",
        "list-item inherit",
        "list-/**/item",
        "list-item()",
        "list-item,flow",
    ] {
        assert!(
            declarations(&format!("display:{value} !important")).is_empty(),
            "{value}"
        );
    }
    for value in [
        "square",
        "inside",
        "decimal disc",
        "decimal()",
        "'text'",
        "url(icon)",
    ] {
        assert!(
            declarations(&format!("list-style-type:{value}")).is_empty(),
            "{value}"
        );
    }
}

#[test]
fn marker_type_inherits_through_boxless_and_non_list_ancestors() {
    let page = "<style>#x{display:list-item!important;list-style-type:DECIMAL!important}
        #size{line-height:calc(10cqw)}</style><main style='width:400px'>\
        <div id=x style='display:none;list-style-type:none;width:50%;container-type:inline-size'>\
        <section id=y style='display:inherit;list-style-type:unset'>\
        <span style='display:contents'><span id=size></span></span></section>\
        <span id=z style='display:unset;list-style-type:initial'></span>\
        <span hidden id=h style='display:list-item!important'></span>\
        <ul id=u></ul><li id=ordinary></li></div></main>";
    for id in ["x", "y"] {
        assert_eq!(style(page, id).display, Display::ListItem);
        assert_eq!(style(page, id).list_style_type, ListStyleType::Decimal);
    }
    assert_eq!(style(page, "size").line_height, 20.);
    assert_eq!(style(page, "size").list_style_type, ListStyleType::Decimal);
    assert_eq!(style(page, "z").display, Display::Inline);
    assert_eq!(style(page, "z").list_style_type, ListStyleType::Disc);
    assert_eq!(style(page, "u").list_style_type, ListStyleType::Disc);
    assert_eq!(style(page, "h").display, Display::None);
    assert_eq!(style(page, "ordinary").display, Display::Block);
}
