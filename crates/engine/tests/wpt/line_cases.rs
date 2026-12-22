pub(super) struct Case {
    pub file: &'static str,
    pub line: usize,
    pub input: &'static str,
    pub reference: Reference,
}

#[derive(Debug, PartialEq)]
pub(super) enum Reference {
    Invalid,
    Pixels(f64),
    NormalKeyword,
}

impl Case {
    pub fn known_gap(&self) -> bool {
        // A gap belongs to one reviewed input and reference. A different
        // calculation at the same line must not inherit the exception.
        let (input, px, gap) = match (self.file, self.line) {
            ("line-height-computed.html", 34) | ("line-height-valid.html", 22) => {
                ("calc(200% + 10px)", 90., false)
            }
            ("line-height-computed.html", 36) => ("calc(10px - 0.5em)", 0., false),
            ("line-height-computed.html", 37) => ("calc(10px + 0.5em)", 30., false),
            ("line-height-computed.html", 39) => ("calc(10 + (sign(2cqw - 10px) * 5))", 200., true),
            ("line-height-computed.html", 40) => ("calc(10% + (sign(2cqw - 10px) * 5%))", 2., true),
            ("line-height-computed.html", 41) => {
                ("calc(10px + (sign(2cqw - 10px) * 5px))", 5., true)
            }
            _ => return false,
        };
        assert_eq!(self.input, input);
        assert_eq!(self.reference, Reference::Pixels(px));
        gap
    }
}

pub(super) fn cases() -> Vec<Case> {
    let mut cases = Vec::new();
    macro_rules! select {
        ($kind:literal, $lines:expr) => {{
            const FILE: &str = concat!("line-height-", $kind, ".html");
            let source = include_str!(concat!(
                "../../../../tests/wpt/line-height-",
                $kind,
                ".html"
            ));
            let mut calls = Vec::new();
            for (index, line) in source.lines().enumerate() {
                if line.trim_start().starts_with("test_") {
                    calls.push(index + 1);
                    cases.push(row(FILE, index + 1, line, $kind));
                }
            }
            // Review any change to the denominator, even if a new call
            // would produce the same pixels as one already selected.
            assert_eq!(calls, $lines, "unreviewed calls in {FILE}");
        }};
    }
    select!(
        "computed",
        [24, 26, 27, 28, 29, 30, 31, 32, 33, 34, 36, 37, 39, 40, 41]
    );
    select!("invalid", [14, 16, 17, 18, 20, 21, 22, 23]);
    select!("valid", [14, 16, 17, 18, 19, 20, 21, 22]);
    cases
}

fn row(file: &'static str, line: usize, source: &'static str, kind: &str) -> Case {
    let args = source
        .strip_prefix(&format!("test_{kind}_value("))
        .and_then(|s| s.strip_suffix(");"))
        .unwrap_or_else(|| panic!("unexpected call at {file}:{line}"));
    let mut fields = args.split(", ").map(literal);
    assert_eq!(fields.next(), Some("line-height"));
    let input = fields.next().unwrap();
    let reference = match (kind, input, fields.next()) {
        ("invalid", _, None) => Reference::Invalid,
        ("computed", "normal", None) => Reference::NormalKeyword,
        ("computed", _, expected) => {
            let px = expected.unwrap_or(input).strip_suffix("px").unwrap();
            Reference::Pixels(px.parse().unwrap())
        }
        // Validity calls have no pixel oracle. Check the fixture's 40px
        // conversion separately from declaration acceptance.
        ("valid", _, None) => Reference::Pixels(match input {
            "normal" => 48.,
            "0" | "0px" | "0%" => 0.,
            "2" | "200%" => 80.,
            "10px" => 10.,
            "calc(200% + 10px)" => 90.,
            _ => panic!("unexpected validity input at {file}:{line}"),
        }),
        _ => panic!("unexpected arguments at {file}:{line}"),
    };
    assert_eq!(fields.next(), None);
    Case {
        file,
        line,
        input,
        reference,
    }
}

fn literal(field: &str) -> &str {
    // Some calls mix quote styles. Require a complete literal for each
    // argument and refuse markup, escapes and declaration separators.
    let quote = field.chars().next().unwrap();
    assert!(matches!(quote, '\'' | '"'));
    let value = field
        .strip_prefix(quote)
        .unwrap()
        .strip_suffix(quote)
        .unwrap();
    assert!(
        !value.is_empty()
            && value
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b" %.*+-()".contains(&b))
    );
    value
}
