pub(super) mod escaped;
#[derive(Debug, PartialEq, Clone, Copy)]
pub(super) enum Token<'a> {
    Name(&'a str),
    Hash(&'a str),
    Quoted(&'a str),
    Number(f64, &'a str),
    Block(&'a str),
    Group(&'a str),
    Function(&'a str, &'a str),
    Space,
    Delim(char),
    Invalid,
}

use Token::*;

pub(super) fn trim<'a, 's>(mut tokens: &'s [Token<'a>]) -> &'s [Token<'a>] {
    while let [Space, rest @ ..] = tokens {
        tokens = rest;
    }
    while let [rest @ .., Space] = tokens {
        tokens = rest;
    }
    tokens
}

pub(super) fn identifier(s: &str) -> bool {
    let first = s.strip_prefix('-').unwrap_or(s);
    first.starts_with(|c: char| c.is_ascii_alphabetic() || matches!(c, '_' | '-') || !c.is_ascii())
}

fn name(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | '-') || !c.is_ascii()
}

fn take<'a>(s: &mut &'a str, n: usize) -> &'a str {
    let (value, rest) = s.split_at(n);
    *s = rest;
    value
}

fn word<'a>(s: &mut &'a str) -> &'a str {
    take(s, s.find(|c| !name(c)).unwrap_or(s.len()))
}

fn number<'a>(s: &mut &'a str) -> Option<Token<'a>> {
    let digits = |c: char| c.is_ascii_digit();
    let unsigned = s.strip_prefix(['-', '+']).unwrap_or(s);
    let mut tail = unsigned.trim_start_matches(digits);
    if let Some(decimal) = tail.strip_prefix('.') {
        if decimal.starts_with(digits) {
            tail = decimal.trim_start_matches(digits);
        }
    }
    if tail.len() == unsigned.len() {
        return None;
    }
    if let Some(exp) = tail.strip_prefix(['e', 'E']) {
        let exponent = exp.strip_prefix(['-', '+']).unwrap_or(exp);
        if exponent.starts_with(digits) {
            tail = exponent.trim_start_matches(digits);
        }
    }
    let value = take(s, s.len() - tail.len()).parse::<f64>().ok()?;
    let unit = if s.starts_with('%') {
        take(s, 1)
    } else {
        word(s)
    };
    Some(if value.is_finite() {
        Number(value, unit)
    } else {
        Invalid
    })
}

fn quoted<'a>(s: &mut &'a str, quote: char) -> Token<'a> {
    let start = *s;
    let mut chars = start.char_indices();
    while let Some((i, c)) = chars.next() {
        if c == quote {
            *s = chars.as_str();
            return Quoted(&start[..i]);
        }
        if matches!(c, '\r' | '\n' | '\x0c') {
            *s = &start[i..];
            return Invalid;
        }
        if c == '\\' {
            chars.next();
        }
    }
    *s = "";
    Invalid
}

fn comment(s: &mut &str) {
    *s = s[2..].split_once("*/").map_or("", |(_, rest)| rest);
}

// Keep nested separators opaque to rule and declaration recovery. An explicit
// stack prevents deep malformed components from exhausting the call stack.
fn group<'a>(s: &mut &'a str, open: char) -> Token<'a> {
    let start = *s;
    let mut stack = vec![open];
    while let Some(c) = s.chars().next() {
        if s.starts_with("/*") {
            comment(s);
            continue;
        }
        take(s, c.len_utf8());
        match c {
            '"' | '\'' => {
                quoted(s, c);
            }
            '\\' => {
                if let Some(c) = s.chars().next() {
                    take(s, c.len_utf8());
                }
            }
            '{' | '[' | '(' => stack.push(c),
            '}' | ']' | ')'
                if matches!(
                    (stack.last(), c),
                    (Some('{'), '}') | (Some('['), ']') | (Some('('), ')')
                ) =>
            {
                stack.pop();
                if stack.is_empty() {
                    let body = &start[..start.len() - s.len() - 1];
                    return match open {
                        '{' => Block(body),
                        '(' => Group(body),
                        _ => Invalid,
                    };
                }
            }
            _ => {}
        }
    }
    Invalid
}

pub(super) fn tokenize(mut s: &str) -> Vec<Token<'_>> {
    let mut tokens = Vec::new();
    while let Some(c) = s.chars().next() {
        if s.starts_with("/*") {
            comment(&mut s);
            continue;
        }
        if let Some(value) = number(&mut s) {
            tokens.push(value);
            continue;
        }
        if identifier(s) || c == '\\' {
            let name = escaped::raw(&mut s);
            if name.is_empty() {
                take(&mut s, 1);
                tokens.push(Invalid);
                continue;
            }
            // Function syntax requires an adjacent opening parenthesis.
            // Removing comments before this check would join distinct tokens.
            tokens.push(if let Some(rest) = s.strip_prefix('(') {
                s = rest;
                match group(&mut s, '(') {
                    Group(args) => Function(name, args),
                    _ => Invalid,
                }
            } else if name.contains('\\') {
                // Only function names support escapes. Never partially match
                // an unsupported selector or property identifier.
                Invalid
            } else {
                Name(name)
            });
            continue;
        }
        take(&mut s, c.len_utf8());
        tokens.push(match c {
            '#' => Hash(word(&mut s)),
            '"' | '\'' => quoted(&mut s, c),
            '{' | '[' | '(' => group(&mut s, c),
            c if c.is_ascii_whitespace() => {
                s = s.trim_start_matches(|c: char| c.is_ascii_whitespace());
                Space
            }
            _ => Delim(c),
        });
    }
    tokens
}
