//! Named font sizes. Browsers base them on a default of 16 px.
use super::*;

/// A length, percentage or one of the named sizes.
pub(super) fn font_size(tokens: &[Token<'_>]) -> Option<Measure> {
    let [Name(word)] = tokens else {
        return Measure::nonnegative(tokens);
    };
    [
        ("xx-small", Measure::Keyword(9.)),
        ("x-small", Measure::Keyword(10.)),
        ("small", Measure::Keyword(13.)),
        ("medium", Measure::Keyword(16.)),
        ("large", Measure::Keyword(18.)),
        ("x-large", Measure::Keyword(24.)),
        ("xx-large", Measure::Keyword(32.)),
        ("xxx-large", Measure::Keyword(48.)),
        ("smaller", Measure::Em(1. / 1.2)),
        ("larger", Measure::Em(1.2)),
    ]
    .into_iter()
    .find_map(|(name, size)| word.eq_ignore_ascii_case(name).then_some(size))
}
