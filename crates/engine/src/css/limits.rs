//! Box limits keep their own cascade slots. The ordinary dimensions stay
//! declared values, since a limit applies only to the used size.
use super::{
    Computed, Edges, Length,
    declaration::{Choice, Specified},
    dimensions::{Size, edge},
    token::Token::{self, Name},
};

#[derive(Clone, Copy)]
pub(super) struct Property {
    slot: usize,
    value: Choice<Size>,
}

impl Property {
    pub fn parse(name: &str, values: &[Token<'_>]) -> Option<Self> {
        let slot = ["min-width", "max-width", "min-height", "max-height"]
            .iter()
            .position(|n| *n == name)?;
        // Each side accepts only its own keyword. Sharing one would admit
        // max-width:auto and discard an earlier valid declaration.
        let absent = if slot.is_multiple_of(2) {
            "auto"
        } else {
            "none"
        };
        let value = Choice::parse(values, false, |tokens| match tokens {
            [Name(s)] if s.eq_ignore_ascii_case(absent) => Some(Size::Auto),
            _ => edge(tokens, true),
        })?;
        Some(Self { slot, value })
    }

    pub fn apply(self, style: &mut Specified) {
        // An initial value over untouched slots needs no optional storage.
        if style.visual.is_none() && matches!(self.value, Choice::Initial) {
            return;
        }
        style.visual.get_or_insert_with(Default::default).limits.0[self.slot] = self.value;
    }
}

#[derive(Default)]
pub(super) struct Draft([Choice<Size>; 4]);

impl Draft {
    pub fn resolve(self, output: &Computed, parent: &Computed, rem: f64) -> Option<Box<Limits>> {
        let mut slot = 0;
        let values = self.0.map(|choice| {
            let inherited = parent.limits().map_or(Length::Auto, |l| l.0[slot]);
            slot += 1;
            choice.resolve(Length::Auto, inherited, |size| {
                size.resolve(output.font.size, rem)
            })
        });
        (values != [Length::Auto; 4]).then(|| Box::new(Limits(values)))
    }
}

/// Minimum and maximum width, then minimum and maximum height. Auto
/// stands for both absent keywords.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Limits([Length; 4]);

/// Used content sizes. An unlimited range leaves every value untouched,
/// including the negative intermediate sizes that callers floor later.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Bounds {
    pub min: f64,
    pub max: f64,
}

impl Default for Bounds {
    fn default() -> Self {
        Self {
            min: f64::NEG_INFINITY,
            max: f64::INFINITY,
        }
    }
}

impl Bounds {
    fn new((min, max): (Option<f64>, Option<f64>)) -> Self {
        // INVARIANT: The minimum wins. Raise the maximum here so ratio
        // transfer and flex shrink never see an inverted interval.
        let min = min.unwrap_or(0.);
        Self {
            min,
            max: max.map_or(f64::INFINITY, |max| max.max(min)),
        }
    }

    pub fn fit(self, value: f64) -> f64 {
        value.min(self.max).max(self.min)
    }
}

impl Computed {
    pub(crate) fn limits(&self) -> Option<&Limits> {
        self.effects()?.limits.as_deref()
    }

    /// Without a basis, a cyclic percentage has no effect and percentage
    /// padding contributes nothing. Placement resolves both again.
    pub(crate) fn width_range(&self, basis: Option<f64>) -> Bounds {
        self.width_range_within(self.border_width, basis)
    }

    /// Collapsed cells are limited around their half of the shared border.
    pub(crate) fn width_range_within(&self, border: Edges<f64>, basis: Option<f64>) -> Bounds {
        let Some(Limits([min, max, ..])) = self.limits() else {
            return Bounds::default();
        };
        let content = |v: &Length| {
            self.content_size_within(border, Some(basis.unwrap_or(0.)), (v.pixels(basis), None))
                .0
        };
        Bounds::new((content(min), content(max)))
    }

    /// Percentages need a definite containing height. Padding always
    /// resolves against the containing width.
    pub(crate) fn height_range(&self, width: f64, height: Option<f64>) -> Bounds {
        let Some(Limits([.., min, max])) = self.limits() else {
            return Bounds::default();
        };
        let content = |v: &Length| self.content_size(Some(width), (None, v.pixels(height))).1;
        Bounds::new((content(min), content(max)))
    }

    /// Flex items shrink to their content floor only with an auto minimum.
    pub(crate) fn auto_min_width(&self) -> bool {
        self.limits().is_none_or(|l| l.0[0] == Length::Auto)
    }

    /// Column items keep their content height only with an auto minimum.
    pub(crate) fn auto_min_height(&self) -> bool {
        self.limits().is_none_or(|l| l.0[2] == Length::Auto)
    }

    /// Replaced boxes with a percentage maximum can shrink to nothing in
    /// a container that is still being measured.
    pub(crate) fn percent_max_width(&self) -> bool {
        self.limits()
            .is_some_and(|l| matches!(l.0[1], Length::Percent(_) | Length::Calc { .. }))
    }

    /// A container query must not guess a width while any limit is unknown.
    pub(super) fn query_width(&self, basis: Option<f64>) -> Option<f64> {
        let width = self.content_width(basis)?;
        let Some(Limits([min, max, ..])) = self.limits() else {
            return Some(width);
        };
        let known = |v: &Length| *v == Length::Auto || v.pixels(basis).is_some();
        (known(min) && known(max)).then(|| self.width_range(basis).fit(width))
    }
}
