use crate::css::{Display, tests::style};

#[test]
fn table_roles_are_atomic_and_inherit_after_root_adjustment() {
    let html = r"<html id=root style='display:table-row'><body id=b style='display:inherit'>
        <table id=t><tr id=r><td id=d></td></tr></table>
        <div id=g style='display:TaBlE-Row-Group'>
        <span id=c style='display:inherit'></span></div>
        <div id=h hidden style='display:table'></div>
        <div id=escaped style='display:table-\63 ell'></div>";
    for id in ["root", "b"] {
        assert_eq!(style(html, id).display, Display::Block);
    }
    for id in ["t", "r", "d"] {
        assert_eq!(style(html, id).display, Display::Inline);
    }
    for id in ["g", "c"] {
        assert_eq!(style(html, id).display, Display::TableRowGroup);
    }
    assert_eq!(style(html, "h").display, Display::None);
    assert_eq!(style(html, "escaped").display, Display::TableCell);
    for value in [
        "table-cell block",
        "table-row table-row",
        "table-row-group flow",
        "table flow",
        "table inline",
        "run-in table",
        "table-column",
        "inline-table",
        "table-caption",
        "table list-item",
    ] {
        let html = format!("<div id=x style='display:none;display:{value}!important'>");
        assert_eq!(style(&html, "x").display, Display::None, "{value}");
    }
}
