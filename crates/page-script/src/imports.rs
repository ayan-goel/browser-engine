//! The modules that a module names in its import and export statements.

/// Only the form `from "x"` or `import "x"` counts. A call `import("x")` is a
/// request that a running script makes, which has narrower rules.
pub fn named(source: &str) -> Vec<&str> {
    let mut found = Vec::new();
    for word in ["from", "import"] {
        let mut rest = source;
        while let Some(at) = rest.find(word) {
            let before = rest[..at].chars().next_back();
            rest = &rest[at + word.len()..];
            if before.is_some_and(|c| c.is_alphanumeric() || matches!(c, '_' | '$' | '.')) {
                continue;
            }
            let tail = rest.trim_start();
            let Some(quote @ ('"' | '\'')) = tail.chars().next() else {
                continue;
            };
            if let Some(end) = tail[1..].find(quote).filter(|end| (1..=2048).contains(end)) {
                found.push(&tail[1..=end]);
            }
        }
    }
    found
}

#[cfg(test)]
#[test]
fn statements_count_and_calls_do_not() {
    let source = "import a from 'a';import'./b';import{c}from\"c\";export*from './d';\
        import('e');x.from('f');transform \"g\"";
    let mut found = named(source);
    found.sort_unstable();
    assert_eq!(found, ["./b", "./d", "a", "c"]);
}
