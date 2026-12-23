use super::{Display, Length, declaration::declarations, tests::style};

#[test]
fn ruby_requires_complete_roles_and_preserves_inheritance() {
    let page = r"<html id=root style='display:ruby'><style>
        #outer{display:rU\62 y/**/InLiNe!important}
        #base{display:ruby\2d base}
        #note{display:RUBY-TEXT}
        </style><body><div id=outer style='display:none'>
        <span id=base><span id=child style='display:inherit'></span></span>
        <span id=note></span><span id=h hidden style='display:ruby-text!important'></span>
        </div><span style='display:run-in'><span id=n style='display:run-in ruby'></span></span>";
    assert_eq!(style(page, "root").display, Display::BlockRuby);
    assert_eq!(style(page, "outer").display, Display::Ruby);
    assert_eq!(style(page, "base").display, Display::RubyBase);
    assert_eq!(style(page, "child").display, Display::RubyBase);
    assert_eq!(style(page, "note").display, Display::RubyText);
    assert_eq!(style(page, "n").display, Display::Ruby);
    assert_eq!(style(page, "h").display, Display::None);
    for value in ["ruby-base", "ruby-text"] {
        let page = format!("<html id=x style='display:{value}'>");
        assert_eq!(style(&page, "x").display, Display::Block);
    }
    for value in [
        "ruby-text-container",
        "ruby-base-container",
        "block ruby-text",
        "ruby-base inline",
        "inline ruby list-item",
        "ruby run-in inline",
        "ruby ruby",
        "ruby flow-root",
        "ruby grid",
        "ruby()",
        "ru/**/by",
    ] {
        let css = format!("display:{value} !important");
        assert!(declarations(&css).is_empty(), "{value}");
        let page = format!("<div id=x style='display:none;{css};width:31px'>");
        let result = style(&page, "x");
        assert_eq!(result.display, Display::None);
        assert_eq!(result.width(), Length::Px(31.));
    }
}
