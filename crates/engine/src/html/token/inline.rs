//! Offline preflight for the restricted inline-script worker. The ordinary
//! parser stays tolerant and never gains an execution callback.
use super::{Token, Tokens};
use crate::html::{Document, NodeKind, decode, tree};

// Limit independent task entries and source copies even when many short
// elements or one large script would fit in the HTML input budget.
const MAX_DOCUMENT: usize = 64 * 1024;
const MAX_SCRIPTS: usize = 16;
const MAX_SOURCE: usize = 16 * 1024;
const MAX_TOTAL: usize = 32 * 1024;

/// Return one tree and a fixed list of normalized sources, or neither.
/// This checks syntax only. The caller must also verify response policy,
/// generation and confinement before any source can run.
pub fn inline_document(bytes: &[u8]) -> Option<(Document, Vec<String>)> {
    if bytes.len() > MAX_DOCUMENT || bytes.contains(&0) {
        return None;
    }
    // Tolerant replacement of a malformed byte could change a program.
    std::str::from_utf8(bytes).ok()?;
    let text = decode::decode([bytes], None).ok()?;
    let scripts = snapshot(&text)?;
    let doc = tree::build(Tokens::new(&text)).ok()?;
    agrees(&doc, &scripts).then_some((doc, scripts))
}

fn snapshot(text: &str) -> Option<Vec<String>> {
    let mut input = Tokens::new(text);
    let mut scripts = Vec::new();
    let mut left = MAX_TOTAL;
    loop {
        let before = input.rest;
        let (name, attrs) = match input.next().ok()? {
            Token::Start(name, attrs) => (name, attrs),
            Token::End(name) if name == "script" => return None,
            // Ordinary parsing also reports EOF for an incomplete tag.
            // Only a clean boundary can finish a script-bearing document.
            Token::Eof if before.is_empty() => break,
            Token::Eof => return None,
            _ => continue,
        };
        // INVARIANT: scan the whole source before releasing any task.
        // Even metadata discarded by tree repair can restrict the page.
        if attrs.keys().any(|key| key.starts_with("on")) {
            return None;
        }
        match name.as_str() {
            "base" | "iframe" | "frameset" | "frame" | "object" | "embed" => return None,
            // The static tokenizer uses scripting-disabled noscript rules.
            // Do not infer executable sources in a different parsing mode.
            "noscript" | "template" | "math" | "svg" | "plaintext" => return None,
            "meta" => {
                if attrs.contains_key("http-equiv")
                    || attrs.get("charset").is_some_and(|v| {
                        !["utf-8", "utf8"]
                            .iter()
                            .any(|s| v.trim_ascii().eq_ignore_ascii_case(s))
                    })
                {
                    return None;
                }
            }
            "script" => {
                let tag = &before[..before.len() - input.rest.len()];
                if scripts.len() == MAX_SCRIPTS || !classic(tag) {
                    return None;
                }
                let script = closed_script(&mut input)?;
                if script.len() > MAX_SOURCE {
                    return None;
                }
                left = left.checked_sub(script.len())?;
                scripts.push(script);
            }
            _ => {}
        }
    }
    scripts
        .iter()
        .any(|s| !s.trim_ascii().is_empty())
        .then_some(scripts)
}

fn classic(tag: &str) -> bool {
    // Inspect the original start tag as well as the parsed name. A map of
    // first attributes alone loses duplicates and self-closing markers.
    let Some(rest) = tag.get(7..).and_then(|s| s.strip_suffix('>')) else {
        return false;
    };
    let rest = rest.trim_ascii();
    if rest.is_empty() {
        return true;
    }
    let Some((key, value)) = rest.split_once('=') else {
        return false;
    };
    if !key.trim_ascii_end().eq_ignore_ascii_case("type") {
        return false;
    }
    let raw = value.trim_ascii();
    let unquoted = ['\'', '"']
        .into_iter()
        .find_map(|q| raw.strip_prefix(q)?.strip_suffix(q))
        .unwrap_or(raw);
    let kind = unquoted.trim_ascii();
    !raw.is_empty()
        && (kind.is_empty()
            || kind.eq_ignore_ascii_case("text/javascript")
            || kind.eq_ignore_ascii_case("application/javascript"))
}

fn closed_script(input: &mut Tokens<'_>) -> Option<String> {
    let start = input.rest;
    let (text, end) = match input.next().ok()? {
        Token::Text(s) => {
            // Escaped script states need a different end-tag algorithm.
            if s.contains("<!--") {
                return None;
            }
            let end = input.rest;
            match input.next().ok()? {
                Token::End(name) if name == "script" => (s, end),
                _ => return None,
            }
        }
        Token::End(name) if name == "script" => (String::new(), start),
        _ => return None,
    };
    let tag = &end[..end.len() - input.rest.len()];
    tag.get(8..)?
        .strip_suffix('>')?
        .trim_ascii()
        .is_empty()
        .then_some(text)
}

fn agrees(document: &Document, scripts: &[String]) -> bool {
    // Tree repair can drop or move nodes. Refuse the entire snapshot
    // unless its exact text sequence matches reachable HTML elements.
    let mut stack = vec![document.root()];
    let mut sources = scripts.iter();
    while let Some(id) = stack.pop() {
        let Some(node) = document.get(id) else {
            return false;
        };
        if matches!(&node.kind, NodeKind::Element { name, .. } if name == "script") {
            let text = match node.children.as_slice() {
                [] => "",
                [child] => match document.get(*child).map(|n| &n.kind) {
                    Some(NodeKind::Text(s)) => s.as_str(),
                    _ => return false,
                },
                _ => return false,
            };
            if sources.next().map(String::as_str) != Some(text) {
                return false;
            }
        } else {
            stack.extend(node.children.iter().rev().copied());
        }
    }
    sources.next().is_none()
}
