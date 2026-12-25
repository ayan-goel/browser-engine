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
    for (id, display) in [
        ("t", Display::Table),
        ("r", Display::TableRow),
        ("d", Display::TableCell),
    ] {
        assert_eq!(style(html, id).display, display);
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
        "table inline block",
        "run-in table list-item",
        "table-column table",
        "table-column-group inline",
        "inline-table block",
        "table-caption flow",
        "table list-item",
    ] {
        let html = format!("<div id=x style='display:none;display:{value}!important'>");
        assert_eq!(style(&html, "x").display, Display::None, "{value}");
    }
}

#[test]
fn table_root_inheritance_and_run_in_adjustment_preserve_inner_roles() {
    use Display::*;
    for (value, expected, root) in [
        ("inline-table", InlineTable, Table),
        ("TABLE/**/run-in", RunInTable, Table),
        (r"table-\63 olumn", TableColumn, Block),
        ("table-column-group", TableColumnGroup, Block),
        ("table-caption", TableCaption, Block),
    ] {
        let page = format!("<html style='display:{value}'><body id=x style='display:inherit'>");
        assert_eq!(style(&page, "x").display, root);
        let page = format!("<div id=t style='display:{value}'><span id=x style='display:inherit'>");
        for id in ["t", "x"] {
            assert_eq!(style(&page, id).display, expected);
        }
    }
    let page =
        "<span style='display:run-in'><s id=t style='display:table'><div id=b></div></s></span>";
    assert_eq!(style(page, "t").display, InlineTable);
    assert_eq!(style(page, "b").display, Block);
}
