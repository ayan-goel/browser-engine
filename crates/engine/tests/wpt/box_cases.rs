pub(super) struct Case {
    pub file: &'static str,
    pub line: usize,
    pub property: &'static str,
    pub input: &'static str,
    pub expected: Expected,
}

#[derive(PartialEq)]
pub(super) enum Expected {
    Invalid,
    Literal,
    Longhands([&'static str; 4]),
}

pub(super) fn cases() -> Vec<Case> {
    let mut cases = Vec::new();
    macro_rules! select {
        ($file:literal, $selected:expr, $excluded:expr) => {{
            let source = include_str!(concat!("../../../../tests/wpt/", $file));
            cases.extend(selection($file, source, &$selected, &$excluded));
        }};
    }

    select!("margin-computed.html", [28, 29, 37, 39, 41, 43], [30, 31]);
    select!("margin-invalid.html", [15, 16, 17, 19, 20, 21, 22], []);
    select!("margin-shorthand.html", [14, 21, 28, 35], []);
    select!(
        "margin-valid.html",
        [15, 16, 18, 19, 20, 26, 27, 29, 30, 31],
        [17, 22, 23, 24, 28]
    );
    select!(
        "padding-computed.html",
        [33, 34, 36, 37, 38, 39],
        [41, 42, 43, 45, 46, 47, 48]
    );
    select!(
        "padding-invalid.html",
        [15, 16, 17, 18, 19, 21, 22, 23, 25, 26],
        []
    );
    select!("padding-shorthand.html", [14, 21, 28, 35], []);
    select!(
        "padding-valid.html",
        [14, 15, 18, 19, 20, 21, 23, 24, 25],
        [16, 28]
    );
    cases
}

fn selection(
    file: &'static str,
    source: &'static str,
    selected: &[usize],
    excluded: &[usize],
) -> Vec<Case> {
    // Account for every call at its original line, including those requiring
    // calculations or resolved values. Never select rows by engine output.
    let lines = source.lines().collect::<Vec<_>>();
    let calls: Vec<_> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.trim_start().starts_with("test_"))
        .map(|(index, _)| index + 1)
        .collect();
    let mut reviewed = [selected, excluded].concat();
    reviewed.sort_unstable();
    assert_eq!(calls, reviewed, "unreviewed selection in {file}");
    selected
        .iter()
        .map(|&line| row(file, line, &lines[line - 1..]))
        .collect()
}

fn row(file: &'static str, line: usize, lines: &[&'static str]) -> Case {
    let (name, kind) = file.strip_suffix(".html").unwrap().split_once('-').unwrap();
    let call = lines[0]
        .strip_prefix(&format!("test_{kind}_value("))
        .unwrap();
    let (property, input, expected) = if kind == "shorthand" {
        let input = call
            .strip_prefix(&format!("'{name}', '"))
            .unwrap()
            .strip_suffix("', {")
            .unwrap();
        let mut fields = lines[1..5].iter();
        let values = ["top", "right", "bottom", "left"].map(|side| {
            let suffix = if side == "left" { "'" } else { "'," };
            fields
                .next()
                .unwrap()
                .trim()
                .strip_prefix(&format!("'{name}-{side}': '"))
                .unwrap()
                .strip_suffix(suffix)
                .unwrap()
        });
        assert_eq!(lines[5], "});");
        (name, input, Expected::Longhands(values))
    } else {
        let (property, input) = call
            .strip_prefix('"')
            .unwrap()
            .strip_suffix("\");")
            .unwrap()
            .split_once("\", \"")
            .unwrap();
        let expected = match kind {
            "invalid" => Expected::Invalid,
            "computed" | "valid" => Expected::Literal,
            _ => panic!("unexpected call at {file}:{line}"),
        };
        (property, input, expected)
    };

    // These literals go into a quoted style attribute. Fail on escapes or
    // markup instead of interpreting JS or changing declaration boundaries.
    assert_eq!(property.split('-').next(), Some(name));
    assert!(
        property
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b == b'-')
    );
    assert!(
        !input.is_empty()
            && input
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b" .%()+-".contains(&b)),
        "unexpected literal at {file}:{line}"
    );
    Case {
        file,
        line,
        property,
        input,
        expected,
    }
}
