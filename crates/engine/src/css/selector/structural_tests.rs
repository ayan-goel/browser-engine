use crate::css::{Length, tests::style};

#[test]
fn child_specificity_is_one_class_even_for_only_child() {
    let html = "<style>a:first-child:last-child{width:21px}a:only-child{width:30px}\
        a:only-child{height:10px}a.item{height:11px}\
        a:nth-child(1):nth-child(odd){color:red}a.item{color:blue}\
        a,#x:nth-child(2){background:red}.item{background:blue}\
        :first-child{padding:4px!important}#x{padding:1px}</style>\
        <nav>front<a id=x class=item></a><!--end--></nav>";
    let result = style(html, "x");
    assert_eq!(result.width(), Length::Px(21.));
    assert_eq!(result.height(), Length::Px(11.));
    assert_eq!(result.color, 0xff0000ff);
    assert_eq!(result.background, 0x0000ffff);
    assert_eq!(result.padding().left, Length::Px(4.));
}

fn admission(arm: &str, accepted: bool) {
    for list in [format!("p,{arm}"), format!("{arm},p")] {
        let source =
            format!("<style>p{{color:blue}}{list}{{color:red}}p{{height:13px}}</style><p id=x>");
        let result = style(&source, "x");
        assert_eq!(
            result.color,
            if accepted { 0xff0000ff } else { 0x0000ffff },
            "{list}"
        );
        assert_eq!(result.height(), Length::Px(13.), "{list}");
    }
}

#[test]
fn limits_apply_per_argument_and_across_an_entire_arm() {
    for count in 15..=17 {
        admission(
            &format!("body:last-child > p{}", ":first-child".repeat(count - 1)),
            count <= 16,
        );
    }
    let full = ":only-child".repeat(16);
    admission(&format!("{full}[id]{} , {full}", "[id]".repeat(15)), true);
    for bytes in 63..=65 {
        admission(
            &format!(":nth-child({}1)", " ".repeat(bytes - 1)),
            bytes <= 64,
        );
    }
    for value in 999_999..=1_000_001 {
        for pattern in [
            format!("{value}"),
            format!("-{value}n"),
            format!("n + {value}"),
            format!("n-{value}"),
        ] {
            admission(&format!(":nth-child({pattern})"), value <= 1_000_000);
        }
    }
}

#[test]
fn unsupported_syntax_rejects_first_and_last_arms_without_swallowing_balanced_rules() {
    for arm in [
        ":nth-child(99999999999999999999999999999999999999999999)",
        ":nth-child(+ 2)",
        ":nth-child(+ n)",
        ":nth-child(n + -1)",
        ":nth-child(1/**/2)",
        ":nth-child(2n--3)",
        ":nth-child(3n+)",
        ":nth-child(1)extra",
        ":nth-child(−2n+1)",
        ":nth-child(é)",
        ":nth-child(1.00000000000000001n)",
        ":nth-child(n+n)",
        ":nth-child(2n-+3)",
        ":nth-child(odd junk)",
        ":nth-child([data])",
        ":nth-last-child(2)",
        ":nth-child/**/(2)",
        ":nth-child(2n;1)",
    ] {
        admission(arm, false);
    }
}

#[test]
fn ancestor_retries_and_deep_child_chains_keep_the_right_positions() {
    let source = format!(
        "<style>main > div:last-child span:only-child{{color:red}}\
        div:nth-child(2){} > span:first-child{{height:7px}}</style>\
        <main><i></i><div>{}<span id=x></span>",
        " > div".repeat(240),
        "<div>".repeat(240)
    );
    let result = style(&source, "x");
    assert_eq!(result.color, 0xff0000ff);
    assert_eq!(result.height(), Length::Px(7.));
}

#[test]
fn count_all_element_types_even_without_boxes() {
    let source = "<style>b:nth-child(3){color:red}b:first-child,b:last-child{height:1px}</style>\
        <div>lead<i hidden></i><!--note--><span style='display:contents'></span>\
        <b id=x></b>tail<u></u></div>";
    let result = style(source, "x");
    assert_eq!(result.color, 0xff0000ff);
    assert_eq!(result.height(), Length::Auto);
}
