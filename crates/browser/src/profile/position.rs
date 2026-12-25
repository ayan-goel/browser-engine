use super::Error;
use super::input::DOCUMENTS;

/// The end of a page, in thousandths of its height.
const END: u16 = 1000;

/// One number for each bundled page. The array bounds the record, and a
/// share of the height stays meaningful when a window has another width.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Positions([Option<u16>; DOCUMENTS.len()]);

impl Positions {
    pub fn get(&self, key: &str) -> Option<u16> {
        self.0[slot(key)?]
    }

    pub fn set(&mut self, key: &str, value: u16) -> Result<(), Error> {
        if value > END {
            return Err(Error::Limit);
        }
        self.0[slot(key).ok_or(Error::Invalid)?] = Some(value);
        Ok(())
    }

    pub fn remove(&mut self, key: &str) {
        if let Some(index) = slot(key) {
            self.0[index] = None;
        }
    }
}

fn slot(key: &str) -> Option<usize> {
    DOCUMENTS.iter().position(|&url| url == key)
}

/// Parse the shell's decimal text. A sign, space or leading zero is refused
/// so that each position has exactly one spelling.
pub(super) fn parse(text: &str) -> Result<u16, Error> {
    let value: u16 = text.parse().map_err(|_| Error::Invalid)?;
    if value.to_string() != text {
        return Err(Error::Invalid);
    }
    if value > END {
        return Err(Error::Limit);
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::super::{Change::*, Mode, Snapshot};
    use super::*;
    use crate::site::{COLOR, GUIDE, HOME};

    fn edit(p: &mut Snapshot, change: super::super::Change<'_>) -> Result<(), Error> {
        *p = p.next(Mode::Normal, p.revision(), change)?;
        Ok(())
    }

    fn visited() -> Snapshot {
        let mut p = Snapshot::default();
        edit(&mut p, RecordHistory(true)).unwrap();
        for key in [HOME, GUIDE] {
            edit(&mut p, Visit(key)).unwrap();
            edit(&mut p, Position(key, 570)).unwrap();
        }
        p
    }

    #[test]
    fn a_position_needs_consent_a_visit_and_a_bounded_value() {
        let mut p = Snapshot::default();
        assert_eq!(edit(&mut p, Position(HOME, 1)), Err(Error::Disabled));
        let mut p = visited();
        assert_eq!(edit(&mut p, Position(COLOR, 1)), Err(Error::Missing));
        assert_eq!(edit(&mut p, Position(HOME, 1001)), Err(Error::Limit));
        for url in ["fixture://reader/index.html#x", "https://reader/index.html"] {
            assert_eq!(edit(&mut p, Position(url, 1)), Err(Error::Invalid));
        }
        let private = p.next(Mode::Private, p.revision(), Position(HOME, 1));
        assert_eq!(private, Err(Error::Private));
        assert_eq!((p.position(HOME), p.position(COLOR)), (Some(570), None));
        for value in [0, 1000] {
            edit(&mut p, Position(HOME, value)).unwrap();
            assert_eq!(p.position(HOME), Some(value));
        }
        // Another visit reorders history and keeps the place.
        edit(&mut p, Visit(GUIDE)).unwrap();
        assert_eq!(p.position(GUIDE), Some(570));
        edit(&mut p, RecordHistory(false)).unwrap();
        assert_eq!(edit(&mut p, Position(HOME, 2)), Err(Error::Disabled));
        assert_eq!(p.position(HOME), Some(1000));
    }

    #[test]
    fn every_removal_of_a_visit_removes_its_position() {
        let mut p = visited();
        edit(&mut p, RemoveVisit(HOME)).unwrap();
        assert_eq!((p.position(HOME), p.position(GUIDE)), (None, Some(570)));
        edit(&mut p, Visit(HOME)).unwrap();
        assert_eq!(p.position(HOME), None);
        let ticket = p.revision();
        edit(&mut p, ClearHistory).unwrap();
        assert_eq!(p.position(GUIDE), None);
        // A place saved just before the clear cannot come back after it.
        let late = p.next(Mode::Normal, ticket, Position(GUIDE, 9));
        assert_eq!(late, Err(Error::Stale));
    }

    #[test]
    fn text_has_one_spelling() {
        assert_eq!(parse("0"), Ok(0));
        assert_eq!(parse("1000"), Ok(1000));
        assert_eq!(parse("1001"), Err(Error::Limit));
        for text in ["", "+1", "-1", "01", " 1", "1.5", "65536", "\u{661}"] {
            assert_eq!(parse(text), Err(Error::Invalid));
        }
    }
}
