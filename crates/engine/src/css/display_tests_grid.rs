use super::*;

#[test]
fn grid_blockifies_only_the_nearest_boxed_children() {
    let page = r"<html id=root style='display:inline-grid'><body id=body style='display:contents'>
        <span id=g style='display:run-in/**/g\72 id'>
        <a id=x style='display:inline-block'><b id=i style='display:inherit'></b><b id=inline></b></a>
        <span id=t style='display:table-cell'></span><span id=m style='display:inline list-item'></span>
        <div hidden id=h style='display:grid!important'></div></span>
        <div><span style='display:run-in'><b id=n style='display:grid'></b></span></div></body>";
    for id in ["g", "root"] {
        assert_eq!(style(page, id).display, Display::Grid);
    }
    for id in ["x", "i", "t"] {
        assert_eq!(style(page, id).display, Display::Block);
    }
    assert_eq!(style(page, "inline").display, Display::Inline);
    assert_eq!(style(page, "body").display, Display::Contents);
    assert_eq!(style(page, "m").display, Display::ListItem);
    assert_eq!(style(page, "h").display, Display::None);
    assert_eq!(style(page, "n").display, Display::InlineGrid);
    for value in [
        "grid grid",
        "inline-grid block",
        "grid list-item",
        "run-in grid inline",
    ] {
        assert!(declarations(&format!("display:{value}")).is_empty());
    }
}

#[test]
fn definite_query_width_survives_grid_but_item_percentages_wait_for_tracks() {
    let html = "<style>span{line-height:13px;line-height:calc(10cqw)}</style>\
        <div style='display:grid;width:200px;container-type:inline-size'>\
        <span id=a></span><div style='width:50%;container-type:inline-size'><span id=b></span></div>\
        <div style='display:inherit;width:70px;container-type:inline-size' id=g><span id=c></span></div></div>";
    assert_eq!(style(html, "g").display, Display::Grid);
    for (id, height) in [("a", 20.), ("b", 13.), ("c", 7.)] {
        assert_eq!(style(html, id).line_height, height);
    }
}
