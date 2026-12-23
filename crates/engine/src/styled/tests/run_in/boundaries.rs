use super::*;

#[test]
fn preserved_newline_keeps_run_in_outside_the_padded_receiver() {
    for mode in ["pre-line", "preserve-breaks nowrap", "break-spaces"] {
        let page = format!(
            "<body style='margin:0;line-height:20px;white-space:{mode}'>\
             <span style='display:run-in'>A</span>\n<div style='padding-left:5px'>B</div>"
        );
        assert_eq!(
            positions(&render(&page, 320.)),
            [("A", 0., 0.), ("B", 5., 20.)],
            "{mode}"
        );
    }
}
