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
        "list-item inline inline",
        "list-item inline list-item",
        "inline flow list-item flow",
        "inline list-item run-in",
        "inline list-item !important junk",
        "list-item run-in flow-root block",
        "list-item flow-root flow",
        "list-item flow-root list-item",
        "inline-block list-item",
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
        "armenian",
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
    assert_eq!(style(page, "ordinary").display, Display::ListItem);
}

#[test]
fn flow_root_inheritance_keeps_block_query_width_and_suppression_rules() {
    let page = r"<html id=root style='display:flow-root'>
        <style>#box {display:BLOCK/**/flow\2d root !important}
        #item {display:L\69 st-item/**/flow-root;container-type:inline-size;width:50%}
        #text {line-height:calc(10cqw)}</style>
        <body><main id=box style='display:none;width:400px'>
        <section id=item><span id=text></span><span id=child style='display:inherit'></span>
        <div id=reset style='display:unset'></div></section>
        <img id=img style='display:inherit'><br id=br style='display:flow-root'>
        <div hidden id=hidden style='display:flow-root!important'></div>
        <script id=script style='display:flow-root!important'>hidden</script></main>";
    for id in ["root", "box", "img", "br"] {
        assert_eq!(style(page, id).display, Display::FlowRoot, "{id}");
    }
    for id in ["item", "child"] {
        assert_eq!(style(page, id).display, Display::FlowRootListItem);
    }
    assert_eq!(style(page, "text").line_height, 20.);
    assert_eq!(style(page, "reset").display, Display::Inline);
    for id in ["hidden", "script"] {
        assert_eq!(style(page, id).display, Display::None);
    }
}

#[test]
fn run_in_adjustments_keep_display_roles_distinct() {
    let html = r"<html id=root style='display:run-in list-item'><style>
        #outer{display:rUn\2d In/**/fLow !important}
        #inner{display:inherit}
        #marked{display:list-item/**/run-in}
        </style><body><div id=outer style='display:none'>
        <i><span id=inner style='display:run-in'></span><span id=nested style='display:run-in list-item'></span></i></div>
        <div id=marked></div>
        <div hidden id=gone style='display:run-in!important'></div>
        <script id=s style='display:run-in'>hidden</script></body>";
    assert_eq!(style(html, "root").display, Display::ListItem);
    assert_eq!(style(html, "outer").display, Display::RunIn);
    assert_eq!(style(html, "inner").display, Display::Inline);
    assert_eq!(style(html, "nested").display, Display::InlineListItem);
    assert_eq!(style(html, "marked").display, Display::RunInListItem);
    for id in ["gone", "s"] {
        assert_eq!(style(html, id).display, Display::None);
    }
}

#[test]
fn inline_list_inherits_only_on_request_and_uses_the_containing_block() {
    let page = r"<html id=root style='display:inline list-item'>
        <style>#item{display:L\69 st-item/**/FLOW/**/INLine!important;width:100px}
        b{line-height:17px;line-height:calc(10cqw)}</style>
        <main style='width:400px;list-style-type:decimal'>
        <span id=item style='display:none'><i id=child style='display:inherit'></i>
        <span id=ordinary></span><div style='width:50%;container-type:inline-size'><b id=half></b></div>
        <span style='display:inherit;width:90px;container-type:inline-size'><b id=missing></b></span>
        <span hidden id=hidden style='display:inherit'></span></span></main>";
    assert_eq!(style(page, "root").display, Display::ListItem);
    for id in ["item", "child"] {
        assert_eq!(style(page, id).display, Display::InlineListItem);
        assert_eq!(style(page, id).list_style_type, ListStyleType::Decimal);
    }
    assert_eq!(style(page, "ordinary").display, Display::Inline);
    assert_eq!(style(page, "half").line_height, 20.);
    assert_eq!(style(page, "missing").line_height, 17.);
    assert_eq!(style(page, "hidden").display, Display::None);
}

#[test]
fn atomic_adjustment_stops_at_an_independent_context() {
    let html = r"<html id=r style='display:run-in flow-root list-item'>
        <style>#box{display:INLine\2d block!important;width:200px;container-type:inline-size}
        b{line-height:calc(10cqw)}</style><body>
        <span style='display:run-in'><i style='display:contents'>
        <div id=x><div id=y></div></div></i></span>
        <span id=box style='display:none'><b id=text></b><span id=child style='display:inherit'></span></span>
        <span id=a style='display:flow-root/**/inline list-item'></span>
        <span id=b style='display:run-in flow-root'><div id=c></div></span>
        <span hidden id=h style='display:inline-block!important'></span>";
    assert_eq!(style(html, "r").display, Display::ListItem);
    for id in ["x", "box", "child"] {
        assert_eq!(style(html, id).display, Display::InlineBlock);
    }
    for id in ["y", "c"] {
        assert_eq!(style(html, id).display, Display::Block);
    }
    assert_eq!(style(html, "a").display, Display::InlineFlowRootListItem);
    assert_eq!(style(html, "b").display, Display::RunInFlowRoot);
    assert_eq!(style(html, "text").line_height, 20.);
    assert_eq!(style(html, "h").display, Display::None);
}

#[test]
fn atomic_percentage_query_cannot_use_a_pre_fixup_parent_width() {
    let page = "<style>b{line-height:17px;line-height:calc(10cqw)}\
        i{display:inline-block;container-type:inline-size;width:50%}</style>\
        <main style='width:400px'><span style='display:run-in flow-root;\
        container-type:inline-size;width:50%'><b id=a></b></span>\
        <span style='display:run-in'><i><b id=b></b></i></span>\
        <span style='display:run-in flow-root;width:120px'><i><b id=c></b></i></span>\
        <div style='width:100px'>Y</div><i><b id=d></b></i></main>";
    for (id, height) in [("a", 17.), ("b", 17.), ("c", 6.), ("d", 20.)] {
        assert_eq!(style(page, id).line_height, height, "{id}");
    }
}
