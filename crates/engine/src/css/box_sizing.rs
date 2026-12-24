use super::{
    Computed, Edges, Length,
    declaration::Choice,
    token::{Token, escaped},
};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum BoxSizing {
    #[default]
    ContentBox,
    BorderBox,
}

impl BoxSizing {
    pub(super) fn parse(tokens: &[Token<'_>]) -> Option<Choice<Self>> {
        let [Token::Name(word) | Token::EscapedName(word)] = tokens else {
            return None;
        };
        // The unlayered fixture cascade has no UA border-box defaults.
        if escaped::matches(word, "inherit") {
            Some(Choice::Inherit)
        } else if ["initial", "unset", "revert", "revert-layer"]
            .iter()
            .any(|v| escaped::matches(word, v))
        {
            Some(Choice::Initial)
        } else if escaped::matches(word, "content-box") {
            Some(Choice::Value(Self::ContentBox))
        } else if escaped::matches(word, "border-box") {
            Some(Choice::Value(Self::BorderBox))
        } else {
            None
        }
    }
}

impl Length {
    pub(crate) fn pixels(self, basis: Option<f64>) -> Option<f64> {
        match self {
            Self::Px(n) => Some(n),
            Self::Percent(n) => Some(basis? * (n / 100.)),
            Self::Calc {
                px,
                percent,
                nonnegative,
            } => {
                // A negative offset may become positive on resize. Clamp only
                // the used padding, preserving signed margins at every width.
                let value = (px + basis? * (percent / 100.)).clamp(f64::MIN, f64::MAX);
                Some(if nonnegative { value.max(0.) } else { value })
            }
            Self::Auto => None,
        }
    }
}

impl Computed {
    pub fn box_sizing(&self) -> BoxSizing {
        self.geometry().units.sizing
    }

    // INVARIANT: Convert declared axes before intrinsic ratio, stretch or
    // shrink. Those algorithms already produce content dimensions. Both
    // padding axes depend on the containing width, even for a definite height.
    pub(crate) fn content_size(
        &self,
        basis: Option<f64>,
        declared: (Option<f64>, Option<f64>),
    ) -> (Option<f64>, Option<f64>) {
        self.content_size_within(self.border_width, basis, declared)
    }

    /// Collapsed cells replace their own border with half of a shared one.
    pub(crate) fn content_size_within(
        &self,
        b: Edges<f64>,
        basis: Option<f64>,
        declared: (Option<f64>, Option<f64>),
    ) -> (Option<f64>, Option<f64>) {
        if self.box_sizing() == BoxSizing::ContentBox {
            return declared;
        }
        let p = self.padding();
        let inset = |v: Length, border| Some(v.pixels(basis)? + border);
        let width = declared
            .0
            .and_then(|w| Some((w - inset(p.left, b.left)? - inset(p.right, b.right)?).max(0.)));
        let height = declared
            .1
            .and_then(|h| Some((h - inset(p.top, b.top)? - inset(p.bottom, b.bottom)?).max(0.)));
        (width, height)
    }

    pub(crate) fn content_width(&self, basis: Option<f64>) -> Option<f64> {
        self.content_size(basis, (self.width().pixels(basis), None))
            .0
    }

    // A definite width contributes to the intrinsic probe with a zero
    // padding basis. A cyclic percentage width leaves the content in control.
    pub(crate) fn intrinsic_width(&self) -> Option<f64> {
        let Length::Px(width) = self.width() else {
            return None;
        };
        self.content_size(Some(0.), (Some(width), None)).0
    }
}
