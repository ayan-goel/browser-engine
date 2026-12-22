pub(super) struct Case {
    pub file: &'static str,
    pub line: usize,
    pub input: String,
    pub expected: Option<u32>,
}

const RGB: &str = "color-computed-rgb.html";
const VALID: &str = "color-valid-rgb.html";

impl Case {
    pub(super) fn known_gap(&self) -> bool {
        self.file == RGB
            && matches!(self.line, 96..=111 | 113..=114 | 117..=124 | 126..=133 | 135..=136)
    }
}

pub(super) fn cases() -> Vec<Case> {
    let mut cases = Vec::new();
    // The reviewed line spans are inclusive. Missing or malformed rows must
    // fail the run rather than silently reduce its denominator.
    let mut select = |file, source: &str, ranges: &[std::ops::RangeInclusive<usize>]| {
        let lines = source.lines().collect::<Vec<_>>();
        for line in ranges.iter().cloned().flatten() {
            cases.push(row(file, line, lines[line - 1]));
        }
    };
    let computed = include_str!("../../../../tests/wpt/color-computed-rgb.html");
    select(
        "color-computed-hex-color.html",
        include_str!("../../../../tests/wpt/color-computed-hex-color.html"),
        &[25..=30],
    );
    select(RGB, computed, &[48..=91]);
    select(
        "color-invalid-hex-color.html",
        include_str!("../../../../tests/wpt/color-invalid-hex-color.html"),
        &[17..=26],
    );
    select(
        "color-invalid-rgb.html",
        include_str!("../../../../tests/wpt/color-invalid-rgb.html"),
        &[17..=20, 22..=47],
    );
    select(
        RGB,
        computed,
        &[96..=111, 113..=114, 117..=124, 126..=133, 135..=136],
    );
    select(
        VALID,
        include_str!("../../../../tests/wpt/color-valid-rgb.html"),
        &[34..=45, 48..=49, 53..=54],
    );
    cases
}

fn row(file: &'static str, line: usize, source: &str) -> Case {
    let fields = source
        .trim()
        .strip_prefix("[\"")
        .and_then(|s| s.strip_suffix("\"],"))
        .unwrap_or_else(|| panic!("unexpected vector at {file}:{line}"))
        .split("\", \"")
        .collect::<Vec<_>>();

    let expected = match fields.as_slice() {
        [_, color, _] if file.starts_with("color-computed-") => Some(rgba(color)),
        [_, color] if file == VALID || (file == RGB && line >= 117) => Some(rgba(color)),
        [_, _] if file.starts_with("color-invalid-") => None,
        _ => panic!("unexpected fields at {file}:{line}"),
    };

    // Only decode the two string escapes in this selection. CSS escapes
    // must reach the engine intact. Never evaluate the upstream scripts.
    let mut input = String::new();
    let mut chars = fields[0].chars();
    while let Some(c) = chars.next() {
        input.push(match c {
            '\\' => match chars.next() {
                Some('\\') => '\\',
                Some('t') => '\t',
                _ => panic!("unknown string escape at {file}:{line}"),
            },
            '"' | '&' | '<' | ';' => panic!("unsafe inline value at {file}:{line}"),
            _ => c,
        });
    }
    assert!(!input.is_empty());
    Case {
        file,
        line,
        input,
        expected,
    }
}

// Read only the canonical WPT expectations, independently of engine CSS.
// Round fractional alpha to the nearest byte for exact RGBA8 comparison.
fn rgba(color: &str) -> u32 {
    let (function, args) = color.strip_suffix(')').unwrap().split_once('(').unwrap();
    let mut channels = args.split(", ");
    let rgb: [u8; 3] = std::array::from_fn(|_| channels.next().unwrap().parse().unwrap());
    let alpha = match (function, channels.next()) {
        ("rgb", None) => 255,
        ("rgba", Some(value)) => {
            let fraction: f64 = value.parse().unwrap();
            assert!((0.0..=1.0).contains(&fraction));
            (fraction * 255.).round() as u8
        }
        _ => panic!("unexpected reference color {color}"),
    };
    assert_eq!(channels.next(), None);
    let [r, g, b] = rgb;
    u32::from_be_bytes([r, g, b, alpha])
}

#[test]
fn preserves_css_escapes_and_normalizes_expected_alpha() {
    let rows = cases();
    assert_eq!(rows[6].input, "rgb(00, 51, 102)");
    assert_eq!(rows[7].input, r"r\gb(00, 51, 102)");
    assert_eq!(rows[8].input, r"r\67 b(00, 51, 102)");
    assert_eq!(rows[13].input, "rgb(0\t,  51 ,255)");
    assert_eq!(rows[28].expected, Some(0xcc00664d));
    assert_eq!(rows[33].expected, Some(0x0033ff6b));
    assert_eq!(rows[50].expected, None);
}
