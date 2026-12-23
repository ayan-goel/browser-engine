const VALID: &str = "white-space-valid.html";
const COMPUTED: &str = "white-space-computed.html";
const INVALID: &str = "white-space-invalid.html";
const SHORTHAND: &str = "white-space-shorthand.html";

#[derive(Debug)]
pub(super) struct Case {
    pub file: &'static str,
    pub line: usize,
    pub input: &'static str,
    pub reference: Option<&'static str>,
}

pub(super) fn cases() -> Vec<Case> {
    let mut cases = Vec::new();
    for (file, source) in [
        (
            VALID,
            include_str!("../../../../tests/wpt/white-space-valid.html"),
        ),
        (
            COMPUTED,
            include_str!("../../../../tests/wpt/white-space-computed.html"),
        ),
        (
            INVALID,
            include_str!("../../../../tests/wpt/white-space-invalid.html"),
        ),
        (
            SHORTHAND,
            include_str!("../../../../tests/wpt/white-space-shorthand.html"),
        ),
    ] {
        for (index, row) in source.lines().enumerate() {
            let line = index + 1;
            // These two statements are the helper body. Count each top-level
            // invocation once, even though it checks both validity and style.
            if file == SHORTHAND && matches!(line, 11 | 12) {
                let kind = if line == 11 { "valid" } else { "computed" };
                assert_eq!(
                    row,
                    format!("  test_{kind}_value(property, specified, serialized);")
                );
            } else if row.trim_start().starts_with("test") {
                cases.push(call(file, line, row));
            }
        }
    }
    assert_eq!(cases.len(), 72);
    cases
}

fn call(file: &'static str, line: usize, row: &'static str) -> Case {
    let (function, args) = row.strip_suffix(");").unwrap().split_once('(').unwrap();
    let mut fields = args.split(", ").map(literal);
    assert_eq!(fields.next(), Some("white-space"));
    let input = fields.next().unwrap();
    let reference = match (file, line, function) {
        (VALID, 14..=19, "test_valid_value") | (COMPUTED, 15..=20, "test_computed_value") => {
            let keywords = [
                "normal",
                "pre",
                "nowrap",
                "pre-wrap",
                "break-spaces",
                "pre-line",
            ];
            let start = if file == VALID { 14 } else { 15 };
            assert_eq!(input, keywords[line - start]);
            Some(input)
        }
        (INVALID, 14..=19, "test_invalid_value")
        | (SHORTHAND, 44..=48 | 83..=87 | 90..=91, "test_invalid_value") => None,
        (SHORTHAND, _, "test_valid_and_computed_value") => {
            let expected = fields.next().unwrap();
            assert_eq!(expected, shorthand_reference(line), "{file}:{line}");
            Some(expected)
        }
        _ => panic!("unreviewed call at {file}:{line}"),
    };
    assert_eq!(fields.next(), None, "{file}:{line}");
    Case {
        file,
        line,
        input,
        reference,
    }
}

fn literal(field: &str) -> &str {
    // Reject expressions, escapes and separators before inserting a keyword
    // sequence into the synthetic document.
    let value = field.strip_prefix('"').unwrap().strip_suffix('"').unwrap();
    assert!(
        !value.is_empty()
            && value
                .bytes()
                .all(|b| b.is_ascii_lowercase() || matches!(b, b' ' | b'-'))
    );
    value
}

// A changed canonical reference needs review even where the declaration
// is currently rejected and cannot affect the computed state.
fn shorthand_reference(line: usize) -> &'static str {
    match line {
        15..=18 => "normal",
        20..=21 => "pre",
        23..=25 => "nowrap",
        27..=29 => "pre-wrap",
        31..=33 => "break-spaces",
        35..=37 => "pre-line",
        40..=41 => "preserve-breaks nowrap",
        51 | 55..=57 => "discard-before",
        52 => "discard-after",
        53 => "discard-inner",
        59..=60 => "preserve discard-before",
        62..=63 => "nowrap discard-after",
        65..=67 => "preserve nowrap discard-inner",
        70..=71 => "discard-before discard-after",
        74..=78 => "discard-before discard-after discard-inner",
        79..=80 => "preserve nowrap discard-before discard-after discard-inner",
        _ => panic!("unreviewed shorthand line {line}"),
    }
}

impl Case {
    pub fn known_gap(&self) -> bool {
        // Only reviewed keyword and alias calls map to supported
        // states. Keep all other positive calls in the failure count.
        self.reference.is_some()
            && !matches!(
                (self.file, self.line),
                (VALID, 14..=17 | 19)
                    | (COMPUTED, 15..=18 | 20)
                    | (SHORTHAND, 15..=18 | 20..=21 | 23..=25 | 27..=29 | 35..=37)
                    | (SHORTHAND, 51..=53 | 55..=57 | 59..=60 | 62..=63 | 65..=67 | 70..=71 | 74..=80)
            )
    }
}
