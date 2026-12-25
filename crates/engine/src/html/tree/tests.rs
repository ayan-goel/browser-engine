//! Original markup with trees written by hand from the Standard's rules.
use super::*;

mod bounds;
mod document;
mod flow;
mod foreign;
mod formatting;
mod tables;

/// Children of `id`. Elements that never have content show no end tag.
fn show(doc: &Document, id: NodeId, out: &mut String) {
    for &child in &doc.get(id).unwrap().children {
        let node = doc.get(child).unwrap();
        assert_eq!(node.parent, Some(id));
        match &node.kind {
            NodeKind::Element { name, attributes } | NodeKind::Foreign { name, attributes } => {
                // A boxless foreign element shows as `s:name`.
                let mark = matches!(node.kind, NodeKind::Foreign { .. });
                let name = format!("{}{name}", if mark { "s:" } else { "" });
                out.push_str(&format!("<{name}"));
                for (key, value) in attributes {
                    out.push_str(&format!(" {key}={value}"));
                }
                out.push('>');
                show(doc, child, out);
                if !matches!(
                    name.as_str(),
                    "br" | "hr" | "img" | "input" | "col" | "link" | "meta"
                ) {
                    out.push_str(&format!("</{name}>"));
                }
            }
            NodeKind::Text(text) => out.push_str(text),
            NodeKind::Comment(text) => out.push_str(&format!("<!--{text}-->")),
            NodeKind::Doctype(text) => out.push_str(&format!("<!{text}>")),
            NodeKind::Document => unreachable!(),
        }
    }
}

fn whole(source: &str) -> String {
    let doc = build(Tokens::new(source)).unwrap();
    let mut out = String::new();
    show(&doc, doc.root(), &mut out);
    out
}

/// Each case is a name, body content and the content of the resulting body.
fn check(cases: &[(&str, &str, &str)]) {
    let mut failed = Vec::new();
    for &(name, source, expected) in cases {
        // State the type, since quirks change where a table may stand.
        let read =
            |source: &str| whole(&format!("<!doctype html>{source}")).replacen("<!html>", "", 1);
        let actual = read(source);
        let expected = format!("<html><head></head><body>{expected}</body></html>");
        if actual != expected {
            println!("{name}: {source}\n  got  {actual}\n  want {expected}");
            failed.push(name);
        }
        // The expected tree is well formed, so reading it changes nothing.
        assert_eq!(read(&expected), expected, "{name} is not a fixed point");
    }
    println!("{} of {} matched", cases.len() - failed.len(), cases.len());
    assert!(failed.is_empty(), "{failed:?}");
}
