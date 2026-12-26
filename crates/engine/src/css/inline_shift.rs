//! Vertical placement of inline boxes. Every box is centered on its line
//! unless `vertical-align` moves it, so one inherited distance from that
//! center describes a whole nested subtree.
use super::{
    Computed, Display, Length, VerticalAlign,
    declaration::{Choice, Specified},
    dimensions::length,
    extra::Draft,
    units::Measure,
};
use crate::layout::Font;

// Far beyond any page, and small enough that line sums stay finite.
const MAX: f64 = 16_777_216.;

/// Set or clear the length that accompanies a baseline keyword.
pub(super) fn set(style: &mut Specified, value: Option<Choice<Measure>>) {
    let extra = style.visual.as_mut().and_then(|v| v.extra.as_mut());
    if value.is_none() && extra.is_none() {
        return;
    }
    style
        .visual
        .get_or_insert_with(Default::default)
        .extra
        .get_or_insert_with(Default::default)
        .raise = value.unwrap_or_default();
}

pub(super) fn raise(
    choice: Choice<Measure>,
    parent: &Computed,
    output: &Computed,
    rem: f64,
) -> Length {
    choice.resolve(Length::Px(0.), parent.raise(), |m| {
        length(m, output.font.size, rem)
    })
}

/// Distance of the baseline below the center of a line of this font.
fn drop(font: Font) -> f64 {
    let (ascent, descent) = font.extents();
    (ascent - descent) / 2.
}

/// Distance of the box's center below its line's center, in pixels.
pub(super) fn resolve(
    extra: Option<&Draft>,
    parent: &Computed,
    output: &Computed,
    rem: f64,
) -> f64 {
    match output.display {
        Display::Inline | Display::InlineListItem => {}
        // A row that cannot be formatted as ruby falls back to plain lines.
        Display::Ruby | Display::RubyBase | Display::RubyText => {}
        Display::Contents => return parent.shift(),
        // Blocks and atomic boxes start lines of their own.
        _ => return 0.,
    }
    let raised = extra.map_or(Length::Px(0.), |e| raise(e.raise, parent, output, rem));
    let align = output.vertical_align();
    let same = parent.font.size == output.font.size && parent.font.mono == output.font.mono;
    if align == VerticalAlign::Baseline && raised == Length::Px(0.) && same {
        return parent.shift();
    }
    let font = parent.font;
    let half = output.line_height / 2.;
    let baseline = drop(font);
    let (ascent, descent) = font.extents();
    // Line up both baselines, then move by the distance downwards.
    let below = |distance: f64| baseline + distance - drop(output.font);
    let own = match align {
        VerticalAlign::Baseline => {
            let up = match raised {
                Length::Percent(n) => n / 100. * output.line_height,
                Length::Px(n) => n,
                _ => 0.,
            };
            below(-up)
        }
        // The proportions that browsers settled on, without their extra pixel.
        VerticalAlign::Sub => below(font.size / 5.),
        VerticalAlign::Super => below(-font.size / 3.),
        VerticalAlign::Middle => baseline - font.x_height() / 2.,
        VerticalAlign::TextTop => baseline - ascent + half,
        VerticalAlign::TextBottom => baseline + descent - half,
        // Both need the finished line, which no single box knows.
        VerticalAlign::Top | VerticalAlign::Bottom => 0.,
    };
    (parent.shift() + own).clamp(-MAX, MAX)
}
