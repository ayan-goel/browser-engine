use super::token::{Token, Tokens};
use super::*;

fn tree(doc: &Document, id: NodeId) -> String {
    let node = doc.get(id).unwrap();
    let (start, end) = match &node.kind {
        NodeKind::Document => ("".to_owned(), "".to_owned()),
        NodeKind::Element { name, .. } | NodeKind::Foreign { name, .. } => {
            (format!("<{name}>"), format!("</{name}>"))
        }
        NodeKind::Text(text) => return text.to_owned(),
        NodeKind::Doctype(_) | NodeKind::Comment(_) => return "".to_owned(),
    };
    let mut output = start;
    for child in &node.children {
        assert_eq!(doc.get(*child).unwrap().parent, Some(id));
        output.push_str(&tree(doc, *child));
    }
    output + &end
}

fn stream(chunks: &[&[u8]]) -> Vec<Token> {
    let decoded = decode::decode(chunks.iter().copied(), None).unwrap();
    let mut source = Tokens::new(&decoded);
    let mut stream = vec![];
    loop {
        let token = source.next().unwrap();
        let done = token == Token::Eof;
        stream.push(token);
        if done {
            break;
        }
    }
    stream
}

#[test]
fn parses_tree_independent_of_network_chunks() {
    let input = "\u{feff}<!doctype html><title>☕ &amp; tea</title><p>A<br>B<p>🌍<widget>hi</widget><pre>\r\n x</pre>".as_bytes();
    let mut expected_tokens = vec![];
    let irregular = [
        &input[..1],
        &input[1..14],
        &input[14..17],
        &[],
        &input[17..],
    ];
    for chunks in [vec![input], input.chunks(1).collect(), irregular.to_vec()] {
        let stream = stream(&chunks);
        if expected_tokens.is_empty() {
            expected_tokens = stream;
        } else {
            assert_eq!(stream, expected_tokens);
        }
        let document = parse(chunks, None).unwrap();
        assert_eq!(
            tree(&document, document.root()),
            "<html><head><title>☕ & tea</title></head><body><p>A<br></br>B</p><p>🌍<widget>hi</widget></p><pre> x</pre></body></html>"
        );
    }
}

#[test]
fn malformed_html_preserves_following_text() {
    let doc = parse(
        [
            b"<head><script>1<3</script></head><body><ul><li>a<li>b</ul><p>5 < 7</other>"
                .as_slice(),
        ],
        None,
    )
    .unwrap();
    assert_eq!(
        tree(&doc, doc.root()),
        "<html><head><script>1<3</script></head><body><ul><li>a</li><li>b</li></ul><p>5 < 7</p></body></html>"
    );
}

#[test]
fn exact_budgets_leave_room_for_implied_nodes() {
    fn check(input: String, limit: &'static str) {
        assert_eq!(
            parse([input.as_bytes()], None).unwrap_err(),
            ParseError::Limit(limit)
        );
    }
    for n in [253, 254] {
        parse(["<div>".repeat(n).as_bytes()], None).unwrap();
    }
    check("<div>".repeat(255), "nesting");
    for n in [255, 256] {
        parse([format!("<p{}>", " a".repeat(n)).as_bytes()], None).unwrap();
    }
    check(format!("<p{}>", " a".repeat(257)), "attributes");

    // Document, html, head and body consume four slots before the first br.
    for n in [99_995, 99_996] {
        parse(["<br>".repeat(n).as_bytes()], None).unwrap();
    }
    check("<br>".repeat(99_997), "nodes");
    for n in [(1 << 20) - 1, 1 << 20] {
        parse(["x".repeat(n).as_bytes()], None).unwrap();
    }
    check("x".repeat((1 << 20) + 1), "token bytes");
}

#[test]
fn normalization_must_fit_the_decoded_budget() {
    let max = 16 << 20;
    let zeros = vec![0; max / 3];
    let exact = decode::decode([zeros.as_slice(), b"x"], None).unwrap();
    assert_eq!(exact.len(), max);
    let over = decode::decode([zeros.as_slice(), b"\xe2"], None);
    assert!(matches!(over, Err(ParseError::Limit("decoded bytes"))));
    let over = decode::decode([vec![0; 8 << 20].as_slice()], None);
    assert!(matches!(over, Err(ParseError::Limit("decoded bytes"))));
}

#[test]
fn resource_bound_is_cumulative() {
    let data = vec![b'a'; 8 << 20];
    assert_eq!(
        decode::decode(data.chunks(4096), None).unwrap().len(),
        data.len()
    );
    assert!(matches!(
        decode::decode([data.as_slice(), b"x"], None),
        Err(ParseError::Limit("input bytes"))
    ));
}

#[test]
fn parses_tags_and_raw_text_without_interpreting_markup_in_scripts() {
    let mut source = Tokens::new(
        "<!DOCTYPE html><!--note--><A HREF=doc?q=a&amp;b href=bad title='1 > 0' hidden>🌍</a><script>if(x<1) '<p>'</SCRIPT>",
    );
    assert_eq!(source.next().unwrap(), Token::Doctype("html".into()));
    assert_eq!(source.next().unwrap(), Token::Comment("note".into()));
    let Token::Start(name, attrs) = source.next().unwrap() else {
        panic!()
    };
    assert_eq!(name, "a");
    assert_eq!(attrs["href"], "doc?q=a&b");
    assert_eq!(attrs["title"], "1 > 0");
    assert_eq!(attrs["hidden"], "");
    assert_eq!(source.next().unwrap(), Token::Text("🌍".into()));
    assert_eq!(source.next().unwrap(), Token::End("a".into()));
    assert!(matches!(source.next(), Ok(Token::Start(_, _))));
    assert_eq!(source.next().unwrap(), Token::Text("if(x<1) '<p>'".into()));
    assert_eq!(source.next().unwrap(), Token::End("script".into()));
    assert_eq!(source.next().unwrap(), Token::Eof);
}

#[path = "fixtures.rs"]
mod fixtures;
