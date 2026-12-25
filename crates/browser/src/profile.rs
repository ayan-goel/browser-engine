//! Local fixture records. Only the trusted shell can supply mode, successful
//! commits, confirmed bookmark intent and a complete ordinary-window snapshot.
#[cfg(test)]
mod storage_tests;
#[cfg(test)]
mod tests;

mod codec;
mod input;
mod native;
mod position;
mod storage;
use input::{MAX_TABS, fixture, label, query};
use position::Positions;
pub use storage::Store;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Normal,
    Private,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Error {
    Private,
    Invalid,
    Limit,
    Disabled,
    Missing,
    Stale,
    Version,
    Damaged,
    Busy,
    UnsafePath,
    Io,
    DurabilityUnknown,
}

pub enum Change<'a> {
    RecordHistory(bool),
    Visit(&'a str),
    /// How much of a recorded page was read, in thousandths of its height.
    Position(&'a str, u16),
    ConfirmBookmark(&'a str),
    Rename(&'a str, &'a str),
    Remove(&'a str),
    Restore(bool),
    SaveTabs(&'a [&'a str]),
    RemoveVisit(&'a str),
    ClearHistory,
    ClearPreferences,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
    revision: u64,
    recording: bool,
    restoring: bool,
    history: Vec<&'static str>,
    positions: Positions,
    bookmarks: Vec<Bookmark>,
    tabs: Vec<&'static str>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bookmark {
    key: &'static str,
    label: String,
}

impl Bookmark {
    pub fn key(&self) -> &'static str {
        self.key
    }

    pub fn label(&self) -> &str {
        &self.label
    }
}

impl Snapshot {
    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn recording(&self) -> bool {
        self.recording
    }

    pub fn restoring(&self) -> bool {
        self.restoring
    }

    pub fn history(&self) -> &[&'static str] {
        &self.history
    }

    /// The last reading position of a visited page, if one was recorded.
    pub fn position(&self, key: &str) -> Option<u16> {
        self.positions.get(key)
    }

    pub fn bookmarks(&self) -> &[Bookmark] {
        &self.bookmarks
    }

    pub fn tabs(&self) -> &[&'static str] {
        &self.tabs
    }

    pub fn find_history(&self, text: &str) -> Result<Vec<&'static str>, Error> {
        let needle = query(text)?;
        Ok(self
            .history
            .iter()
            .copied()
            .filter(|key| key.contains(&needle))
            .collect())
    }

    pub fn find_bookmarks(&self, text: &str) -> Result<Vec<&Bookmark>, Error> {
        let needle = query(text)?;
        Ok(self
            .bookmarks
            .iter()
            .filter(|b| b.key.contains(&needle) || b.label.to_lowercase().contains(&needle))
            .collect())
    }

    pub fn next(&self, mode: Mode, expected: u64, change: Change<'_>) -> Result<Self, Error> {
        if mode == Mode::Private {
            return Err(Error::Private);
        }
        if expected != self.revision {
            return Err(Error::Stale);
        }
        // Advance even on an empty clear. A queued save may still hold an older
        // ticket. Failed edits never publish a partial list or a new revision.
        let mut next = self.clone();
        next.revision = self.revision.checked_add(1).ok_or(Error::Limit)?;
        next.apply(change)?;
        Ok(next)
    }

    fn apply(&mut self, change: Change<'_>) -> Result<(), Error> {
        use Change::*;
        match change {
            RecordHistory(enabled) => self.recording = enabled,
            Visit(_) if !self.recording => return Err(Error::Disabled),
            Visit(url) => {
                let key = fixture(url)?;
                self.history.retain(|&prior| prior != key);
                self.history.insert(0, key);
            }
            Position(_, _) if !self.recording => return Err(Error::Disabled),
            Position(url, value) => {
                let key = fixture(url)?;
                // A position belongs to a visit. Without one it would survive
                // the removal that the person already confirmed.
                if !self.history.contains(&key) {
                    return Err(Error::Missing);
                }
                self.positions.set(key, value)?;
            }
            ConfirmBookmark(url) => {
                let key = fixture(url)?;
                if !self.bookmarks.iter().any(|b| b.key == key) {
                    self.bookmarks.push(Bookmark {
                        key,
                        label: String::new(),
                    });
                }
            }
            Rename(url, name) => {
                let index = self.index(url)?;
                self.bookmarks[index].label = label(name)?;
            }
            Remove(url) => {
                self.bookmarks.remove(self.index(url)?);
            }
            Restore(enabled) => {
                self.restoring = enabled;
                if !enabled {
                    self.tabs.clear();
                }
            }
            SaveTabs(_) if !self.restoring => return Err(Error::Disabled),
            SaveTabs(keys) => {
                // Repeated tabs are meaningful. Bound them separately from the
                // distinct history and bookmark sets to cap work on every edit.
                if keys.len() > MAX_TABS {
                    return Err(Error::Limit);
                }
                self.tabs = keys
                    .iter()
                    .map(|key| fixture(key))
                    .collect::<Result<_, _>>()?;
            }
            RemoveVisit(url) => {
                let key = fixture(url)?;
                if !self.history.contains(&key) {
                    return Err(Error::Missing);
                }
                // The visit and every saved copy share one commit point.
                // Preserve order and multiplicity for all other tabs.
                self.history.retain(|&prior| prior != key);
                self.positions.remove(key);
                self.tabs.retain(|&tab| tab != key);
            }
            ClearHistory => {
                self.history.clear();
                self.positions = Positions::default();
                self.tabs.clear();
            }
            ClearPreferences => {
                self.recording = false;
                self.apply(Restore(false))?;
            }
        }
        Ok(())
    }

    fn index(&self, url: &str) -> Result<usize, Error> {
        let key = fixture(url)?;
        self.bookmarks
            .iter()
            .position(|b| b.key == key)
            .ok_or(Error::Missing)
    }
}
