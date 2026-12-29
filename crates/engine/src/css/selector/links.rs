use crate::css::tests::style;

#[test]
fn unvisited_links_match_without_browsing_history() {
    let html = r#"<style>
        a:link {color:black;text-decoration:none}
        a:visited {color:purple}
        .meta a:link,.meta a:visited {color:#828282}
        :any-link {width:7px}
        a {color:red}
        </style><a id=x href="">one</a><a id=y>two</a>
        <div class=meta><a id=z href=next>three</a></div>
        <map><area href=/ id=area></map><div id=no href=next></div>"#;
    let x = style(html, "x");
    assert_eq!(x.color, 0x000000ff);
    assert!(!x.underline);
    assert_eq!(style(html, "y").color, 0xff0000ff);
    assert_eq!(style(html, "z").color, 0x828282ff);
    assert_eq!(style(html, "area").width(), crate::css::Length::Px(7.));
    assert_ne!(style(html, "no").width(), crate::css::Length::Px(7.));
}
