//! The JSON reader's limits and refusals, independent of the list's fields.
use super::super::json::{
    Fault, MAX_BYTES, MAX_DEPTH, MAX_ITEMS, MAX_TEXT, MAX_VALUES, Value, parse,
};
use super::good;

fn text(value: &str) -> Result<Value, Fault> {
    Ok(Value::Text(value.to_owned()))
}

#[test]
fn accepted_values_keep_their_meaning() {
    assert_eq!(
        parse(b" [ 0 , 7 ]\r\n\t"),
        Ok(Value::Array(vec![Value::Number(0), Value::Number(7)]))
    );
    assert_eq!(parse(b"{}"), Ok(Value::Object(vec![])));
    assert_eq!(
        parse(b"9223372036854775807"),
        Ok(Value::Number(i64::MAX as u64))
    );
    assert_eq!(
        parse(br#""\"\\\/\b\f\n\r\t\u0041""#),
        text("\"\\/\x08\x0c\n\r\tA")
    );
    assert_eq!(parse(br#""\ud83d\ude00""#), text("\u{1f600}"));
    assert_eq!(parse("\"é\u{7f}\"".as_bytes()), text("é\u{7f}"));
}

#[test]
fn each_malformed_input_has_one_refusal() {
    for (input, fault) in [
        (&b""[..], Fault::Size),
        (b"\"\xff\"", Fault::Encoding),
        (b"\"\xc0\xaf\"", Fault::Encoding),
        (b"\"\xed\xa0\x80\"", Fault::Encoding),
        (b"\xef\xbb\xbf{}", Fault::Syntax),
        (b" ", Fault::Syntax),
        (b"{} {}", Fault::Trailing),
        (b"[]\0", Fault::Trailing),
        (b"[1,]", Fault::Syntax),
        (b"[1 2]", Fault::Syntax),
        (b"[,1]", Fault::Syntax),
        (br#"{"a":1,}"#, Fault::Syntax),
        (br#"{"a" 1}"#, Fault::Syntax),
        (b"{a:1}", Fault::Syntax),
        (b"[1}", Fault::Syntax),
        (b"// x\n{}", Fault::Syntax),
        (b"null", Fault::Syntax),
        (b"tru", Fault::Syntax),
        (b"True", Fault::Syntax),
        (b"true1", Fault::Syntax),
        (b"false_", Fault::Trailing),
        (b"-1", Fault::Syntax),
        (b"01", Fault::Number),
        (b"1.0", Fault::Number),
        (b"1e3", Fault::Number),
        (b"0x1", Fault::Number),
        (b"9223372036854775808", Fault::Number),
        (b"99999999999999999999999", Fault::Number),
        (b"\"a", Fault::Syntax),
        (b"\"a\nb\"", Fault::Text),
        (br#""\x41""#, Fault::Text),
        (br#""\u12""#, Fault::Text),
        (br#""\u+123""#, Fault::Text),
        (br#""\ud83d""#, Fault::Text),
        (br#""\ud83d\u0041""#, Fault::Text),
        (br#""\ude00""#, Fault::Text),
    ] {
        assert_eq!(parse(input), Err(fault), "{}", input.escape_ascii());
    }
}

#[test]
fn a_repeated_name_is_refused_even_when_escaped_or_nested() {
    for input in [
        r#"{"key":1,"key":1}"#,
        r#"{"key":1,"other":2,"k\u0065y":3}"#,
        r#"[{"a":{"key":1,"key":2}}]"#,
    ] {
        assert_eq!(parse(input.as_bytes()), Err(Fault::Duplicate));
    }
    // The same name in two objects is ordinary.
    assert!(parse(br#"[{"key":1},{"key":1}]"#).is_ok());
}

#[test]
fn every_limit_is_exact() {
    let nested = |depth: usize| [vec![b'['; depth], vec![b']'; depth]].concat();
    assert!(parse(&nested(MAX_DEPTH)).is_ok());
    assert_eq!(parse(&nested(MAX_DEPTH + 1)), Err(Fault::Depth));
    // An unclosed run must stop at the same depth, not at the stack's end.
    assert_eq!(parse(&vec![b'['; MAX_BYTES]), Err(Fault::Depth));

    let items = |count: usize| format!("[{}]", vec!["1"; count].join(","));
    assert!(parse(items(MAX_ITEMS).as_bytes()).is_ok());
    assert_eq!(parse(items(MAX_ITEMS + 1).as_bytes()), Err(Fault::Count));

    let quoted = |len: usize| format!("\"{}\"", "a".repeat(len));
    assert!(parse(quoted(MAX_TEXT).as_bytes()).is_ok());
    assert_eq!(parse(quoted(MAX_TEXT + 1).as_bytes()), Err(Fault::Text));

    // The outer array and 127 rows of 512 leave room for 510 more values.
    let rows = |last: usize| {
        let mut rows = vec![items(MAX_ITEMS); 127];
        rows.extend([items(last), "1".to_owned()]);
        format!("[{}]", rows.join(","))
    };
    let room = MAX_VALUES - 1 - 127 * (MAX_ITEMS + 1) - 2;
    assert!(parse(rows(room).as_bytes()).is_ok());
    assert_eq!(parse(rows(room + 1).as_bytes()), Err(Fault::Count));

    let mut padded = vec![b' '; MAX_BYTES];
    padded[0] = b'1';
    assert!(parse(&padded).is_ok());
    padded.push(b' ');
    assert_eq!(parse(&padded), Err(Fault::Size));
}

#[test]
fn no_truncated_list_is_accepted() {
    let text = good();
    for end in 0..text.len() {
        assert!(parse(&text.as_bytes()[..end]).is_err(), "{end}");
    }
}

#[test]
fn base64_has_one_spelling() {
    let decode = super::super::base64::decode;
    for (text, bytes) in [
        ("", &b""[..]),
        ("Zg==", b"f"),
        ("Zm8=", b"fo"),
        ("Zm9v", b"foo"),
        ("+/+/", &[0xfb, 0xff, 0xbf]),
    ] {
        assert_eq!(decode(text).as_deref(), Some(bytes));
    }
    for bad in [
        "Zg", "Zg=", "Zh==", "Zm9=", "Zg==Zg==", "=Zg=", "Z===", "====", "Zm 9", "-_-_", "Zm9v\n",
    ] {
        assert_eq!(decode(bad), None, "{bad}");
    }
}
