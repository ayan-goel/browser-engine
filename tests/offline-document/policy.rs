//! A deliberately small vocabulary for generated programs. QuickJS still
//! checks syntax. This filter is not a sandbox for arbitrary JavaScript.
const WORDS: &[&str] = &[
    "const",
    "let",
    "out",
    "i",
    "step",
    "new",
    "ArrayBuffer",
    "function",
    "return",
    "throw",
    "Error",
    "try",
    "catch",
    "for",
    "document",
    "getElementById",
    "textContent",
    "Promise",
    "resolve",
    "then",
    "queueMicrotask",
    "setTimeout",
    "setInterval",
    "clearInterval",
];

fn program(mut source: &str) -> bool {
    // Admit only literal text, decimal digits, fixed names and operators.
    // Exclude escapes, computed properties, comments and dynamic imports.
    // A line starting with --> is a legacy comment in classic scripts.
    if source.trim().is_empty() || source.contains("-->") {
        return false;
    }
    while let Some(first) = source.as_bytes().first() {
        if *first == b'\'' {
            let Some((text, rest)) = source[1..].split_once('\'') else {
                return false;
            };
            if !text.chars().all(|c| c.is_alphanumeric() || c == ' ') {
                return false;
            }
            source = rest;
        } else if first.is_ascii_alphabetic() {
            let tail = source.trim_start_matches(|c: char| c.is_ascii_alphanumeric());
            if !WORDS.contains(&&source[..source.len() - tail.len()]) {
                return false;
            }
            source = tail;
        } else if first.is_ascii_digit() || b" (){};,.=+<>-\n\t".contains(first) {
            source = &source[1..];
        } else {
            return false;
        }
    }
    true
}

pub(super) fn scripts(source: &str) -> Option<Vec<&str>> {
    // Check the complete envelope before creating a VM. HTML error recovery
    // can otherwise hide ignored attributes or an unterminated script.
    let mut rest = source.strip_prefix(r#"<p id="out">idle</p>"#)?;
    let mut scripts = Vec::new();
    while !rest.trim_ascii_start().is_empty() {
        let tag = rest.trim_ascii_start();
        let body = tag
            .strip_prefix("<script>")
            .or_else(|| tag.strip_prefix(r#"<script type="text/javascript">"#))?;
        let (code, next) = body.split_once("</script>")?;
        if !program(code) {
            return None;
        }
        scripts.push(code);
        rest = next;
    }
    (!scripts.is_empty()).then_some(scripts)
}
