//! What the page's sheets say about `display`. Libraries ask whether an
//! element is hidden before they show it, so a guess would leave it hidden.
//! This reads that one property and leaves all layout to the renderer.

/// One rule: its selectors, the value and whether it is marked important.
pub type Rule = (String, String, bool);

/// Most rules one page can have. Utility sheets have a few hundred.
const MAX_RULES: usize = 8_192;

/// Add the rules of one sheet that apply now, in their order.
pub fn read(sheet: &str, holds: &dyn Fn(&str) -> bool, out: &mut Vec<Rule>) {
    let plain = without_comments(sheet);
    block(&plain, holds, 0, out);
}

fn without_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("/*") {
        out.push_str(&rest[..at]);
        match rest[at + 2..].find("*/") {
            Some(end) => rest = &rest[at + 2 + end + 2..],
            None => return out,
        }
    }
    out.push_str(rest);
    out
}

/// The length of the block that starts here, up to its closing brace.
fn extent(text: &str) -> usize {
    let (mut depth, mut quote, mut skip) = (0, 0, false);
    for (at, byte) in text.bytes().enumerate() {
        if std::mem::take(&mut skip) {
            continue;
        }
        match byte {
            b'\\' => skip = true,
            b'"' | b'\'' if quote == 0 => quote = byte,
            _ if quote == byte => quote = 0,
            _ if quote != 0 => {}
            b'{' => depth += 1,
            b'}' if depth == 0 => return at,
            b'}' => depth -= 1,
            _ => {}
        }
    }
    text.len()
}

fn block(mut text: &str, holds: &dyn Fn(&str) -> bool, depth: u8, out: &mut Vec<Rule>) {
    while let Some(open) = text.find(['{', ';']) {
        let head = text[..open].trim();
        if text.as_bytes()[open] == b';' {
            text = &text[open + 1..];
            continue;
        }
        let inside = &text[open + 1..];
        let end = extent(inside);
        let body = &inside[..end];
        text = inside.get(end + 1..).unwrap_or("");
        if let Some(query) = head.strip_prefix("@media") {
            if depth < 8 && holds(query.trim()) {
                block(body, holds, depth + 1, out);
            }
        } else if head.starts_with("@supports") || head.starts_with("@layer") {
            if depth < 8 {
                block(body, holds, depth + 1, out);
            }
        } else if !head.starts_with('@')
            && let Some((value, important)) = display(body)
            && out.len() < MAX_RULES
        {
            out.push((head.to_owned(), value, important));
        }
    }
}

fn display(body: &str) -> Option<(String, bool)> {
    // Most rules say nothing about it.
    if !["display", "DISPLAY"]
        .iter()
        .any(|word| body.contains(word))
    {
        return None;
    }
    let mut found = None;
    for part in body.split(';') {
        let Some((name, value)) = part.split_once(':') else {
            continue;
        };
        if !name.trim().eq_ignore_ascii_case("display") {
            continue;
        }
        let value = value.trim().to_ascii_lowercase();
        let plain = value.strip_suffix("!important").map(str::trim);
        found = Some((plain.unwrap_or(&value).to_owned(), plain.is_some()));
    }
    found.filter(|(value, _)| !value.is_empty() && !value.contains(['{', '(']))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules_about_display_keep_their_order_and_media() {
        let sheet = "a{color:red}/* .x{display:none} */.m , .n>b{margin:0;DISPLAY : none}\
            @import url(x.css);@media print{.p{display:none}}@media screen{@supports (a:b){.s{display:flex!important}}}\
            @font-face{src:url(display)}.q:before{content:'}';display:block;}\
            @keyframes k{from{display:none}}.v{--display:none;display:var(--x)}.last{display:none";
        let mut rules = vec![];
        read(sheet, &|query| query == "screen", &mut rules);
        let rule = |a: &str, b: &str, c| (a.to_owned(), b.to_owned(), c);
        assert_eq!(
            rules,
            [
                rule(".m , .n>b", "none", false),
                rule(".s", "flex", true),
                rule(".q:before", "block", false),
                rule(".last", "none", false),
            ]
        );
    }
}
