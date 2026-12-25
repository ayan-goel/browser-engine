//! SVG, MathML and elements whose content is only text.
use super::*;
use crate::html::{MAX_DEPTH, Quirks};

/// Foreign names print with a prefix that no markup has, so these results
/// cannot be read back.
fn compare(cases: &[(&str, &str)]) {
    for (source, expected) in cases {
        let expected = format!("<html><head></head><body>{expected}</body></html>");
        assert_eq!(whole(source), expected, "{source}");
    }
}

#[test]
fn drawings() {
    compare(&[
        (
            "<svg><path d=a/><g><circle/><rect></g>1</svg>2",
            "<svg><s:path d=a/><s:g><s:circle></s:circle><s:rect></s:rect></s:g>1</s:path></svg>2",
        ),
        (
            "<svg><path d='a'/><path d=b /></svg>2",
            "<svg><s:path d=a></s:path><s:path d=b></s:path></svg>2",
        ),
        ("<p>1<svg/>2", "<p>1<svg></svg>2</p>"),
        (
            "<svg VIEWBOX='0 0 1 1'><LINEARgradient GradientUnits=x xlink:HREF=y></SVG>1",
            "<svg viewBox=0 0 1 1><s:linearGradient gradientUnits=x xlink:href=y></s:linearGradient></svg>1",
        ),
        // Names shared with HTML keep none of its behavior.
        (
            "<svg><title>1<b>2</b></title><style>a{}<g/></style><script>x<g/></script><a href=b>3</a></svg>4",
            "<svg><s:title>1<b>2</b></s:title><s:style>a{}<s:g></s:g></s:style>\
             <s:script>x<s:g></s:g></s:script><s:a href=b>3</s:a></svg>4",
        ),
        (
            "<svg><title/><style/>1</svg>2",
            "<svg><s:title></s:title><s:style></s:style>1</svg>2",
        ),
        (
            "<svg><foreignObject><p>1<li>2</p></li><table><td>3</table></foreignObject>4</svg>5",
            "<svg><s:foreignObject><p>1</p><li>2<p></p></li><table><tbody><tr><td>3</td></tr></tbody></table></s:foreignObject>4</svg>5",
        ),
        (
            "<svg><![CDATA[1 < 2 &amp;]]></svg>3",
            "<svg>1 < 2 &amp;</svg>3",
        ),
        (
            "<svg><desc><![CDATA[1]]></desc></svg>",
            "<svg><s:desc>1</s:desc></svg>",
        ),
        ("1<![CDATA[2]]>3", "1<!--[CDATA[2]]-->3"),
        (
            "<table><svg><g/></svg><td>1",
            "<svg><s:g></s:g></svg><table><tbody><tr><td>1</td></tr></tbody></table>",
        ),
    ]);
}

#[test]
fn html_closes_a_drawing_that_was_left_open() {
    compare(&[
        ("<svg><g>1<p>2", "<svg><s:g>1</s:g></svg><p>2</p>"),
        (
            "<svg><g><div>1</div></g></svg>2",
            "<svg><s:g></s:g></svg><div>1</div>2",
        ),
        (
            "<svg><font>1</font><font color=a>2",
            "<svg><s:font>1</s:font></svg><font color=a>2</font>",
        ),
        ("<svg><g></p>1", "<svg><s:g></s:g></svg><p></p>1"),
        ("<svg><g></br>1", "<svg><s:g></s:g></svg><br>1"),
        ("<svg><desc></p>1", "<svg><s:desc><p></p>1</s:desc></svg>"),
        ("<div><svg><g></div>1", "<div><svg><s:g></s:g></svg></div>1"),
        ("<svg></g></b>1</svg>2", "<svg>1</svg>2"),
    ]);
}

#[test]
fn formulas() {
    compare(&[
        (
            "<math><mi>x</mi><mo>&lt;</mo><mn>1</mn><mspace/></math>2",
            "<math><mi>x</mi><mo><</mo><mn>1</mn><mspace></mspace></math>2",
        ),
        (
            "<math><mtext>1<b>2</b><mglyph/></mtext></math>3",
            "<math><mtext>1<b>2</b><mglyph></mglyph></mtext></math>3",
        ),
        (
            "<math><semantics><mi>x</mi><annotation>y</annotation></semantics></math>",
            "<math><semantics><mi>x</mi><s:annotation>y</s:annotation></semantics></math>",
        ),
        (
            "<math><annotation-xml encoding=Text/HTML><p>1</p></annotation-xml><annotation-xml><svg><g/></svg><p>2",
            "<math><s:annotation-xml encoding=Text/HTML><p>1</p></s:annotation-xml>\
             <s:annotation-xml><svg><s:g></s:g></svg></s:annotation-xml></math><p>2</p>",
        ),
        (
            "<math DefinitionURL=a><script>1</script><title>2</title><a href=b>3</a></math>4",
            "<math definitionURL=a><s:script>1</s:script><s:title>2</s:title><s:a href=b>3</s:a></math>4",
        ),
    ]);
}

#[test]
fn text_only_elements() {
    compare(&[
        (
            "<iframe src=a><p>1</iframe>2<noembed><b>3</noembed>4",
            "<iframe src=a><p>1</iframe>2<noembed><b>3</noembed>4",
        ),
        ("<p>1<xmp><b>2</p></xmp>3", "<p>1</p><xmp><b>2</p></xmp>3"),
        (
            "<p>1<noframes><b>2</noframes>3",
            "<p>1<noframes><b>2</noframes>3</p>",
        ),
        (
            "1<plaintext><b>2</plaintext>3",
            "1<plaintext><b>2</plaintext>3</plaintext>",
        ),
        ("<iframe><p>1", "<iframe><p>1</iframe>"),
    ]);
}

#[test]
fn a_large_or_deep_drawing_never_refuses_the_page() {
    let many = format!("<svg>{}</svg><p>1", "<path d='M0 0'/>".repeat(20_000));
    assert!(whole(&many).ends_with("</svg><p>1</p></body></html>"));
    // Without self-closing tags the same shapes nest until the limit.
    for open in ["<path>", "<g>", "<g>x<title>y</title>"] {
        let deep = format!("<svg>{}</svg><p>1", open.repeat(5000));
        let doc = build(Tokens::new(&deep)).unwrap();
        assert!(bounds::verify(&doc) <= MAX_DEPTH);
        assert!(whole(&deep).ends_with("</svg><p>1</p></body></html>"));
    }
    // Formulas have boxes, so their depth still counts.
    let deep = "<math>".to_owned() + &"<mrow>".repeat(300);
    assert_eq!(bounds::error(&deep), ParseError::Limit("nesting"));
}

#[test]
fn the_document_type_selects_quirks() {
    let mode = |source: &str| build(Tokens::new(source)).unwrap().quirks();
    assert_eq!(mode("<!doctype html><p>1"), Quirks::No);
    assert_eq!(mode("<!--a--> <!DOCTYPE HTML>"), Quirks::No);
    assert_eq!(mode("<p>1<!doctype html>"), Quirks::Full);
    assert_eq!(mode(""), Quirks::Full);
    assert_eq!(
        whole("<p>1<table>"),
        "<html><head></head><body><p>1<table></table></p></body></html>"
    );
    assert_eq!(
        whole("<!doctype html><p>1<table>"),
        "<!html><html><head></head><body><p>1</p><table></table></body></html>"
    );
}

#[test]
fn a_drawing_is_labeled_by_its_title() {
    let label = |source: &str| {
        let doc = build(Tokens::new(source)).unwrap();
        let html = *doc.get(doc.root()).unwrap().children.last().unwrap();
        let body = doc.get(html).unwrap().children[1];
        doc.label(doc.get(body).unwrap().children[0])
    };
    assert_eq!(
        label("<svg><g/><title> a \n b </title><title>c</title>").unwrap(),
        "a b"
    );
    for source in ["<svg>", "<svg><title> ", "<svg><g><title>a", "<p><title>a"] {
        assert_eq!(label(source), None, "{source}");
    }
    let long = format!("<svg><title>{}", "x".repeat(9999));
    assert_eq!(label(&long).unwrap().len(), 64);
}
