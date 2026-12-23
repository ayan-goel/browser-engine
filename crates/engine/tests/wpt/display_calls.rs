use super::{COMPUTED, Case, INVALID, Reference};

pub(super) fn calls(file: &'static str, source: &'static str, function: &str) -> Vec<Case> {
    let mut cases = Vec::new();
    for (index, row) in source.lines().enumerate() {
        let line = index + 1;
        if !row.trim_start().starts_with("test_") {
            continue;
        }
        let (name, fields) = row.strip_suffix(");").unwrap().split_once('(').unwrap();
        let mut fields = fields.split(", ").map(literal);
        let property = fields.next().unwrap();
        let input = fields.next().unwrap();
        let reference = if name == "test_display_affected" {
            assert_eq!(file, COMPUTED);
            Reference::AffectedBy(property)
        } else {
            assert_eq!(name, function, "{file}:{line}");
            assert_eq!(property, "display");
            if file == INVALID {
                Reference::Invalid
            } else {
                Reference::Keyword(fields.next().unwrap_or(input))
            }
        };
        assert_eq!(fields.next(), None, "{file}:{line}");
        cases.push(Case {
            file,
            line,
            input,
            reference,
        });
    }
    cases
}

fn literal(field: &str) -> &str {
    // Only the reviewed keyword alphabet may enter a synthetic style.
    // Refuse expressions, escapes, markup and declaration separators.
    let value = field.strip_prefix('"').unwrap().strip_suffix('"').unwrap();
    assert!(
        !value.is_empty()
            && value
                .bytes()
                .all(|b| b.is_ascii_lowercase() || matches!(b, b' ' | b'-'))
    );
    value
}
