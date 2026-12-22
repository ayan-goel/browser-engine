use super::Error;
use crate::site::{COLOR, GUIDE, HOME};

pub(super) const MAX_TABS: usize = 16;

// Stable one-based disk IDs. Never reorder these slots in schema version one.
pub(super) const DOCUMENTS: [&str; 3] = [HOME, GUIDE, COLOR];

pub(super) fn fixture(key: &str) -> Result<&'static str, Error> {
    // INVARIANT: Never normalize input into eligibility. Only these compiled
    // document constants can survive the call, even if the reader adds routes.
    DOCUMENTS
        .into_iter()
        .find(|&allowed| key == allowed)
        .ok_or(Error::Invalid)
}

pub(super) fn label(text: &str) -> Result<String, Error> {
    // Shell-entered names only. Reject control, URL and directional syntax
    // before storage. The byte limit also bounds UTF-8 validation on reload.
    if text.len() > 64 {
        return Err(Error::Limit);
    }
    if text.is_empty()
        || text.trim() != text
        || !text
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '\''))
    {
        return Err(Error::Invalid);
    }
    Ok(text.to_owned())
}

pub(super) fn query(text: &str) -> Result<String, Error> {
    // Bound case conversion before allocating. Searches never become records.
    if text.len() > 128 {
        return Err(Error::Limit);
    }
    Ok(text.to_lowercase())
}
