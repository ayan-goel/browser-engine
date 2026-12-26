//! Room for inline boxes that `vertical-align` moved off the line's center.
use super::*;
use fragments::Fragment;
use inline::Span;

/// Height of the centered boxes, then the space that the moved ones need
/// above and below it. Ordinary lines leave both at zero.
pub(super) fn measure<'a>(
    line: &[Span<'a>],
    active: &[Fragment<'a>],
    strut: f64,
    bare: bool,
) -> (f64, f64, f64) {
    let mut height = strut;
    let (mut above, mut below) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    let spans = line.iter().filter(|span| !bare || span.bare());
    let open = active.iter().filter(|_| !bare).map(Fragment::extent);
    for (box_height, shift) in spans.map(Span::extent).chain(open) {
        if shift == 0. {
            height = height.max(box_height);
        } else {
            above = above.max(box_height / 2. - shift);
            below = below.max(box_height / 2. + shift);
        }
    }
    let half = height / 2.;
    (height, (above - half).max(0.), (below - half).max(0.))
}
