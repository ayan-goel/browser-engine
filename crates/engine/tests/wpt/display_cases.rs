const VALID: &str = "display-valid.html";
const COMPUTED: &str = "display-computed.html";
const INVALID: &str = "display-invalid.html";

#[derive(Debug)]
pub(super) struct Case {
    pub file: &'static str,
    pub line: usize,
    pub input: &'static str,
    pub reference: Reference,
}

#[derive(Debug, PartialEq)]
pub(super) enum Reference {
    Keyword(&'static str),
    Invalid,
    AffectedBy(&'static str),
}

pub(super) fn cases() -> Vec<Case> {
    let mut valid = calls(
        VALID,
        include_str!("../../../../tests/wpt/display-valid.html"),
        "test_valid_value",
    );
    let computed = calls(
        COMPUTED,
        include_str!("../../../../tests/wpt/display-computed.html"),
        "test_computed_value",
    );
    let invalid = calls(
        INVALID,
        include_str!("../../../../tests/wpt/display-invalid.html"),
        "test_invalid_value",
    );

    // Both positive files contain the same inputs and canonical references.
    // Require each pair at its reviewed lines before counting it twice.
    assert_eq!(valid.len(), 108);
    assert_eq!(computed.len(), 112);
    for (a, b) in valid.iter().zip(&computed) {
        assert_eq!(a.known_gap(), b.known_gap());
        assert_eq!((a.input, &a.reference), (b.input, &b.reference));
    }
    assert_eq!(invalid.len(), 55);
    for (case, line) in invalid.iter().zip(17..=71) {
        assert_eq!(case.line, line);
    }

    // Pin each scripted group so no ordinary literal can become a skip.
    for (case, (line, property, value)) in computed[108..].iter().zip([
        (187, "position", "absolute"),
        (188, "position", "fixed"),
        (189, "float", "left"),
        (190, "float", "right"),
    ]) {
        assert_eq!((case.line, case.input), (line, value));
        assert_eq!(case.reference, Reference::AffectedBy(property));
    }
    valid.extend(computed);
    valid.extend(invalid);
    valid
}

fn calls(file: &'static str, source: &'static str, function: &str) -> Vec<Case> {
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

impl Case {
    pub fn known_gap(&self) -> bool {
        let Reference::Keyword(expected) = self.reference else {
            return false;
        };
        // Pin input and reference separately because aliases compute to a
        // different spelling. All other positive calls still require review.
        let supported = match (self.file, self.line) {
            (VALID, 26) | (COMPUTED, 29) => ("inline-block", "inline-block"),
            (VALID, 87) | (COMPUTED, 89) => ("flow-root inline", "inline-block"),
            (VALID, 88) | (COMPUTED, 90) => ("inline flow-root", "inline-block"),
            (VALID, 105) | (COMPUTED, 107) => {
                ("flow-root inline list-item", "inline flow-root list-item")
            }
            (VALID, 106) | (COMPUTED, 108) => {
                ("inline flow-root list-item", "inline flow-root list-item")
            }
            (VALID, 107) | (COMPUTED, 109) => {
                ("flow-root list-item inline", "inline flow-root list-item")
            }
            (VALID, 108) | (COMPUTED, 110) => {
                ("inline list-item flow-root", "inline flow-root list-item")
            }
            (VALID, 109) | (COMPUTED, 111) => {
                ("list-item inline flow-root", "inline flow-root list-item")
            }
            (VALID, 110) | (COMPUTED, 112) => {
                ("list-item flow-root inline", "inline flow-root list-item")
            }
            (VALID, 114) | (COMPUTED, 116) => ("flow-root run-in", "run-in flow-root"),
            (VALID, 115) | (COMPUTED, 117) => ("run-in flow-root", "run-in flow-root"),
            (VALID, 132) | (COMPUTED, 134) => {
                ("flow-root run-in list-item", "run-in flow-root list-item")
            }
            (VALID, 133) | (COMPUTED, 135) => {
                ("run-in flow-root list-item", "run-in flow-root list-item")
            }
            (VALID, 134) | (COMPUTED, 136) => {
                ("flow-root list-item run-in", "run-in flow-root list-item")
            }
            (VALID, 135) | (COMPUTED, 137) => {
                ("run-in list-item flow-root", "run-in flow-root list-item")
            }
            (VALID, 136) | (COMPUTED, 138) => {
                ("list-item run-in flow-root", "run-in flow-root list-item")
            }
            (VALID, 137) | (COMPUTED, 139) => {
                ("list-item flow-root run-in", "run-in flow-root list-item")
            }
            (VALID, 23) | (COMPUTED, 26) => ("inline", "inline"),
            (VALID, 24) | (COMPUTED, 27) => ("block", "block"),
            (VALID, 27) | (COMPUTED, 30) => ("table", "table"),
            (VALID, 28) | (COMPUTED, 31) => ("inline-table", "inline-table"),
            (VALID, 33) | (COMPUTED, 36) => ("table-column-group", "table-column-group"),
            (VALID, 34) | (COMPUTED, 37) => ("table-column", "table-column"),
            (VALID, 36) | (COMPUTED, 39) => ("table-caption", "table-caption"),
            (VALID, 93) | (COMPUTED, 95) => ("table inline", "inline-table"),
            (VALID, 94) | (COMPUTED, 96) => ("inline table", "inline-table"),
            (VALID, 120) | (COMPUTED, 122) => ("table run-in", "run-in table"),
            (VALID, 121) | (COMPUTED, 123) => ("run-in table", "run-in table"),
            (VALID, 29) | (COMPUTED, 32) => ("table-row-group", "table-row-group"),
            (VALID, 30) | (COMPUTED, 33) => ("table-header-group", "table-header-group"),
            (VALID, 31) | (COMPUTED, 34) => ("table-footer-group", "table-footer-group"),
            (VALID, 32) | (COMPUTED, 35) => ("table-row", "table-row"),
            (VALID, 35) | (COMPUTED, 38) => ("table-cell", "table-cell"),
            (VALID, 66) | (COMPUTED, 68) => ("table block", "table"),
            (VALID, 67) | (COMPUTED, 69) => ("block table", "table"),
            (VALID, 37) | (COMPUTED, 40) => ("none", "none"),
            (VALID, 43) | (COMPUTED, 46) => ("contents", "contents"),
            (VALID, 49) | (COMPUTED, 51) => ("ruby", "ruby"),
            (VALID, 50) | (COMPUTED, 52) => ("ruby-base", "ruby-base"),
            (VALID, 51) | (COMPUTED, 53) => ("ruby-text", "ruby-text"),
            (VALID, 68) | (COMPUTED, 70) => ("block ruby", "block ruby"),
            (VALID, 69) | (COMPUTED, 71) => ("ruby block", "block ruby"),
            (VALID, 95) | (COMPUTED, 97) => ("inline ruby", "ruby"),
            (VALID, 96) | (COMPUTED, 98) => ("ruby inline", "ruby"),
            (VALID, 122) | (COMPUTED, 124) => ("run-in ruby", "run-in ruby"),
            (VALID, 123) | (COMPUTED, 125) => ("ruby run-in", "run-in ruby"),
            (VALID, 47) | (COMPUTED, 49) => ("flow", "block"),
            (VALID, 58) | (COMPUTED, 60) => ("block flow", "block"),
            (VALID, 59) | (COMPUTED, 61) => ("flow block", "block"),
            (VALID, 25) | (COMPUTED, 28) => ("list-item", "list-item"),
            (VALID, 53) | (COMPUTED, 55) => ("flow list-item", "list-item"),
            (VALID, 54) | (COMPUTED, 56) => ("list-item flow", "list-item"),
            (VALID, 70) | (COMPUTED, 72) => ("block list-item", "list-item"),
            (VALID, 71) | (COMPUTED, 73) => ("list-item block", "list-item"),
            (VALID, 72) | (COMPUTED, 74) => ("flow block list-item", "list-item"),
            (VALID, 73) | (COMPUTED, 75) => ("block flow list-item", "list-item"),
            (VALID, 74) | (COMPUTED, 76) => ("flow list-item block", "list-item"),
            (VALID, 75) | (COMPUTED, 77) => ("block list-item flow", "list-item"),
            (VALID, 76) | (COMPUTED, 78) => ("list-item block flow", "list-item"),
            (VALID, 77) | (COMPUTED, 79) => ("list-item flow block", "list-item"),
            (VALID, 48) | (COMPUTED, 50) => ("flow-root", "flow-root"),
            (VALID, 55) | (COMPUTED, 57) => ("flow-root list-item", "flow-root list-item"),
            (VALID, 56) | (COMPUTED, 58) => ("list-item flow-root", "flow-root list-item"),
            (VALID, 60) | (COMPUTED, 62) => ("flow-root block", "flow-root"),
            (VALID, 61) | (COMPUTED, 63) => ("block flow-root", "flow-root"),
            (VALID, 78) | (COMPUTED, 80) => ("flow-root block list-item", "flow-root list-item"),
            (VALID, 79) | (COMPUTED, 81) => ("block flow-root list-item", "flow-root list-item"),
            (VALID, 80) | (COMPUTED, 82) => ("flow-root list-item block", "flow-root list-item"),
            (VALID, 81) | (COMPUTED, 83) => ("block list-item flow-root", "flow-root list-item"),
            (VALID, 82) | (COMPUTED, 84) => ("list-item block flow-root", "flow-root list-item"),
            (VALID, 83) | (COMPUTED, 85) => ("list-item flow-root block", "flow-root list-item"),
            (VALID, 85) | (COMPUTED, 87) => ("inline flow", "inline"),
            (VALID, 86) | (COMPUTED, 88) => ("flow inline", "inline"),
            (VALID, 97) | (COMPUTED, 99) => ("inline list-item", "inline list-item"),
            (VALID, 98) | (COMPUTED, 100) => ("list-item inline", "inline list-item"),
            (VALID, 99) | (COMPUTED, 101) => ("flow inline list-item", "inline list-item"),
            (VALID, 100) | (COMPUTED, 102) => ("inline flow list-item", "inline list-item"),
            (VALID, 101) | (COMPUTED, 103) => ("flow list-item inline", "inline list-item"),
            (VALID, 102) | (COMPUTED, 104) => ("inline list-item flow", "inline list-item"),
            (VALID, 103) | (COMPUTED, 105) => ("list-item inline flow", "inline list-item"),
            (VALID, 104) | (COMPUTED, 106) => ("list-item flow inline", "inline list-item"),
            (VALID, 46) | (COMPUTED, 48) => ("run-in", "run-in"),
            (VALID, 112) | (COMPUTED, 114) => ("run-in flow", "run-in"),
            (VALID, 113) | (COMPUTED, 115) => ("flow run-in", "run-in"),
            (VALID, 124) | (COMPUTED, 126) => ("run-in list-item", "run-in list-item"),
            (VALID, 125) | (COMPUTED, 127) => ("list-item run-in", "run-in list-item"),
            (VALID, 126) | (COMPUTED, 128) => ("flow run-in list-item", "run-in list-item"),
            (VALID, 127) | (COMPUTED, 129) => ("run-in flow list-item", "run-in list-item"),
            (VALID, 128) | (COMPUTED, 130) => ("flow list-item run-in", "run-in list-item"),
            (VALID, 129) | (COMPUTED, 131) => ("run-in list-item flow", "run-in list-item"),
            (VALID, 130) | (COMPUTED, 132) => ("list-item run-in flow", "run-in list-item"),
            (VALID, 131) | (COMPUTED, 133) => ("list-item flow run-in", "run-in list-item"),
            (VALID, 19..=20 | 40..=41 | 62..=65 | 89..=92 | 116..=119)
            | (COMPUTED, 22..=23 | 43..=44 | 64..=67 | 91..=94 | 118..=121) => {
                return true;
            }
            _ => panic!("unreviewed display call {self:?}"),
        };
        assert_eq!((self.input, expected), supported);
        false
    }
}
