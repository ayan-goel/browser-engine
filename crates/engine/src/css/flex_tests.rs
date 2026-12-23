use super::{Display, declarations, style};

#[test]
fn flex_adjusts_only_box_children_after_inheritance() {
    let page = r"<html id=root style='display:inline-flex'><body style='display:block'>
        <div id=row style='display:Fl\65 x inline'><span id=pass style='display:contents'>
        <span id=item><b id=inside></b></span><a id=atom style='display:inline-block'></a>
        <i id=marked style='display:inline list-item'></i><img id=hidden hidden>
        <i id=nested style='display:run-in flex'></i></span>
        <div id=copy style='display:inherit'></div></div>
        <span style='display:run-in'><span id=prefix style='display:flex'></span></span>";
    for (id, expected) in [
        ("root", Display::Flex),
        ("row", Display::InlineFlex),
        ("pass", Display::Contents),
        ("item", Display::Block),
        ("inside", Display::Inline),
        ("atom", Display::Block),
        ("marked", Display::ListItem),
        ("hidden", Display::None),
        ("nested", Display::Flex),
        ("copy", Display::Flex),
        ("prefix", Display::InlineFlex),
    ] {
        assert_eq!(style(page, id).display, expected, "{id}");
    }
    for bad in [
        "inline-flex block",
        "flex inline-flex",
        "inline flex list-item",
        "flow-root flex",
        "flex()",
        "inline-flex inline",
    ] {
        assert!(declarations(&format!("display:{bad}")).is_empty(), "{bad}");
    }
}

#[test]
fn flex_basis_is_not_a_definite_size_before_shrink() {
    let page = "<style>b{line-height:17px;line-height:calc(10cqw)}</style>\
        <div style='display:flex;container-type:inline-size;width:300px'>\
        <b id=a></b><span style='display:contents'><div style='width:200px;container-type:inline-size'>\
        <b id=b></b></div></span></div>";
    assert_eq!(style(page, "a").line_height, 30.);
    assert_eq!(style(page, "b").line_height, 17.);
}
