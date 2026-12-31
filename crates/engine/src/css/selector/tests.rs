use crate::css::{Length, tests::style};

#[test]
fn attribute_specificity_counts_each_test_and_only_matching_arms() {
    let html = "<style>[href][href]{width:21px} a.quick{width:19px}\
        [aria-current=page]{height:11px} .quick{height:12px}\
        [href],#absent{color:red} a.quick{color:blue}\
        #x{background:red} a[href].quick{background:blue}\
        [href] {margin:5px!important;padding:4px!important}\
        </style><a id=x class=quick href=go aria-current=page \
        style='margin:2px;padding:3px!important'></a>";
    let link = style(html, "x");
    assert_eq!(link.width(), Length::Px(21.));
    assert_eq!(link.height(), Length::Px(12.));
    assert_eq!(link.color, 0x0000ffff);
    assert_eq!(link.background, 0xff0000ff);
    assert_eq!(link.margin().left, Length::Px(5.));
    assert_eq!(link.padding().left, Length::Px(3.));
}

#[test]
fn invalid_first_or_last_arm_never_keeps_a_valid_prefix() {
    for bad in [
        "[data-k[attr]]",
        "[data-k==k]",
        "[data-k][",
        "[data-k]?",
        "[data-k]a",
        "[data-k~ =k]",
        "[data-k=one two]",
        "[*|href]",
        "[data-k=x]#123",
        "[data-k='a\nb']",
        "[data-k=foo[bar]]",
    ] {
        for list in [format!("a{bad},a"), format!("a,a{bad}")] {
            let html = format!(
                "<style>a{{color:blue}}{list}{{color:red}}</style>\
                <style>a{{height:8px}}</style><a id=x data-k=k></a>"
            );
            let result = style(&html, "x");
            assert_eq!(result.color, 0x0000ffff, "{list}");
            assert_eq!(result.height(), Length::Px(8.));
        }
    }
}

#[test]
fn siblings_states_and_parts_keep_the_rest_of_their_list() {
    let color = |selector: &str| {
        let html = format!(
            "<style>{selector}{{color:red}}</style><main lang=en-US><h2 class=a></h2><i></i>\
            <p id=x class='card md:w-1/2'>t<b></b></p><p title=Foobar></p></main>"
        );
        style(&html, "x").color == 0xff0000ff
    };
    for hit in [
        "h2 ~ p",
        "i + p",
        ".a + i + p",
        ".a ~ p",
        "main > .a ~ #x",
        "p:hover, p",
        "p::selection, p",
        "p::-webkit-scrollbar, p",
        "p:has(> b)",
        "p:has(+ [title*=oba])",
        "p:not(:has(i))",
        "main:lang(en) p",
        ".md\\:w-1\\/2",
        "p:first-of-type",
        "p:nth-last-child(2)",
        "p:nth-last-of-type(2)",
        ":is(h1, main) > p",
        "p:not(.absent, #none)",
        ":where(:root) p",
        "p:not(:empty)",
        "p:not(:hover):not(:focus-visible)",
        "p:not(div p, h2 + p)",
    ] {
        assert!(color(hit), "{hit}");
    }
    for miss in [
        "p:hover",
        "h2 + p",
        "p ~ p",
        "p + i",
        "p::before",
        "p::-moz-selection, p",
        "p::nonsense, p",
        "p:nonsense, p",
        "p:has(> i)",
        "p:has(i, .absent)",
        "p:has(~ i)",
        ".md:w-1, p",
        "p:last-of-type",
        "p:empty",
        "> p, p",
        "p >, p",
        "p:lang(e)",
        "p:not(:is(p))",
        "p::before p, p",
    ] {
        assert!(!color(miss), "{miss}");
    }
}

#[test]
fn comments_preserve_names_and_operators_without_merging_adjacent_identifiers() {
    let html = "<style>p[data-k/**/ ~= /**/Ok i]{color:blue}\
        p, [data-/**/k]{color:red} p,[data-k=O/**/k]{display:none}</style>\
        <p id=x data-k='one&#12;oK' DATA-K=no>";
    let result = style(html, "x");
    assert_eq!(result.color, 0x0000ffff);
    assert_eq!(result.display, crate::css::Display::Block);
}

#[test]
fn a_valid_missing_attribute_keeps_sibling_arms_without_relaxing_the_subject() {
    let html = "<style>p,p[attr]{color:blue} [attr], [id=x][attr]{color:red}</style><p id=x>";
    assert_eq!(style(html, "x").color, 0x0000ffff);
}

#[test]
fn word_and_suffix_boundaries_do_not_match_partial_tokens_or_split_scalars() {
    let html = "<style>[class~=Jum], [title$='x'], [title$=toolong]{color:red}\
        [class~=Jump], [title$='é']{background:blue}</style>\
        <p id=x class='Jump' title='café'>";
    let result = style(html, "x");
    assert_eq!(result.color, 0x000000ff);
    assert_eq!(result.background, 0x0000ffff);
}

#[test]
fn simple_dom_queries_consume_exactly_one_supported_test() {
    use super::SimpleSelector;
    use crate::html::parse;

    let mut doc = parse([b"<!doctype html>".as_slice()], None).unwrap();
    let element = doc.create_element("section").unwrap();
    doc.set_attribute(element, "class", "foo\tBar").unwrap();
    doc.set_attribute(element, "id", "intro-1").unwrap();
    doc.set_attribute(element, "data-k", "a],b").unwrap();
    for query in [
        " Section ",
        ".Bar",
        "#intro-1",
        "[DATA-k]",
        "[data-k='a],b']",
    ] {
        let selector = SimpleSelector::parse(query).unwrap();
        assert!(selector.matches(&doc, element), "{query}");
        assert!(!selector.matches(&doc, doc.root()), "{query}");
    }
    for query in [".bar", "#Intro-1", "[data-k='A],b']"] {
        assert!(!SimpleSelector::parse(query).unwrap().matches(&doc, element));
    }
    // Without a document type, names in class and ID selectors ignore case.
    let mut old = parse([b"<p>".as_slice()], None).unwrap();
    let element = old.create_element("p").unwrap();
    old.set_attribute(element, "class", "Bar").unwrap();
    old.set_attribute(element, "id", "intro").unwrap();
    old.set_attribute(element, "data-k", "a").unwrap();
    for (query, found) in [(".bAR", true), ("#Intro", true), ("[data-k=A]", false)] {
        let selector = SimpleSelector::parse(query).unwrap();
        assert_eq!(selector.matches(&old, element), found, "{query}");
    }
    for bad in [
        "", " ", ".", "#", "#2", "π", "#π", ".a.b", "p,div", "p i", "p#x", "p/**/", "p/*", "[id]x",
        "[id][id]", "[id=]", "[id", ":root", ":is(p)", "*",
    ] {
        assert!(SimpleSelector::parse(bad).is_none(), "{bad}");
    }
    for n in 513..=515 {
        assert_eq!(SimpleSelector::parse(&"a".repeat(n)).is_some(), n <= 514);
        let brackets = format!("[x{}]", " ".repeat(n - 3));
        assert_eq!(SimpleSelector::parse(&brackets).is_some(), n <= 514);
    }
}
