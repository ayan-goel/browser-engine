//! Element defaults applied before author declarations.
use super::*;

impl Text {
    pub fn defaults(name: &str, link: bool, query_width: Option<f64>) -> Self {
        let size = match name {
            "h1" => Some(2.),
            "h2" => Some(1.5),
            "h3" => Some(1.17),
            "h4" => Some(1.),
            "h5" => Some(0.83),
            "h6" => Some(0.67),
            "sub" | "sup" | "small" => Some(1. / 1.2),
            "big" => Some(1.2),
            _ => None,
        };
        let enabled = |yes| if yes { Value(true) } else { Inherit };
        Self {
            query_width,
            size: size.map_or(Inherit, |em| Value(Measure::Em(em))),
            // A raised or lowered line must not stretch its neighbors.
            height: if matches!(name, "sub" | "sup") {
                Value(Height::Normal)
            } else {
                Inherit
            },
            align: Inherit,
            bold: enabled(matches!(
                name,
                "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "b" | "strong" | "th"
            )),
            italic: enabled(matches!(
                name,
                "i" | "em" | "cite" | "dfn" | "var" | "address"
            )),
            family: if matches!(
                name,
                "pre" | "xmp" | "listing" | "plaintext" | "code" | "samp" | "kbd" | "tt"
            ) {
                Value(Family::Monospace)
            } else {
                Inherit
            },
            underline: enabled(link || matches!(name, "u" | "ins")),
            trim: Initial,
            white_space: if matches!(name, "pre" | "xmp" | "listing" | "plaintext") {
                Value(WhiteSpace::Pre)
            } else {
                Inherit
            },
        }
    }

    pub fn set_named_size(&mut self, px: f64) {
        self.size = Value(Measure::Keyword(px));
    }

    /// Controls keep their own small text whatever surrounds them.
    pub fn control(&mut self, centered: bool) {
        self.reset();
        self.size = Value(Measure::Px(40. / 3.));
        self.family = Initial;
        self.trim = Initial;
        if centered {
            self.align = Value(TextAlign::Center.into());
        }
    }

    /// A text box keeps the lines that were written into it.
    pub fn area(&mut self) {
        self.family = Value(Family::Monospace);
        self.white_space = Value(WhiteSpace::PreWrap);
    }

    /// Quirk: a table starts from the initial text styles.
    pub fn reset(&mut self) {
        self.size = Initial;
        self.height = Initial;
        self.align = Initial;
        self.bold = Initial;
        self.italic = Initial;
        self.underline = Initial;
        self.white_space = Initial;
    }
}
