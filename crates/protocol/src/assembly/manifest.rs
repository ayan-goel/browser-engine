use crate::{Error, Grammar, Operation, Phase, References, Resource};
use resources::MediaType;
use std::collections::{BTreeSet, VecDeque};

/// Scans for sheets. Each one costs a renderer and a round of fetches.
const ROUNDS: u8 = 3;

/// The ordered phases and names of one document, shared by both formats.
pub(super) struct Manifest {
    grammar: Grammar,
    tab: u64,
    document: u64,
    complete: u8,
    /// First scans so far.
    rounds: u8,
    last: u64,
    pending: Option<Operation>,
    seen: BTreeSet<String>,
    outstanding: VecDeque<String>,
}

impl Manifest {
    pub fn new(grammar: Grammar, tab: u64, document: u64) -> Result<Self, Error> {
        Operation::new(tab, document, 1)?;
        Ok(Self {
            grammar,
            tab,
            document,
            complete: 0,
            rounds: 0,
            last: 0,
            pending: None,
            seen: BTreeSet::new(),
            outstanding: VecDeque::new(),
        })
    }

    pub fn operation(&self, request: u64) -> Result<Operation, Error> {
        Operation::new(self.tab, self.document, request)
    }

    pub fn begin(&mut self, phase: Phase, id: Operation) -> Result<(), Error> {
        let [tab, document, request] = id.ids();
        // A page may ask again for sheets that the last ones import.
        let again = phase == Phase::Sheets && self.complete == 1 && self.can_repeat();
        if (phase as u8 != self.complete + 1 && !again)
            || self.pending.is_some()
            || !self.outstanding.is_empty()
            || [tab, document] != [self.tab, self.document]
            || request <= self.last
        {
            return Err(Error::Unauthorized);
        }
        if again {
            self.complete = 0;
        }
        self.rounds += u8::from(phase == Phase::Sheets);
        self.last = request;
        self.pending = Some(id);
        Ok(())
    }

    /// Whether another scan for sheets is still allowed.
    pub fn can_repeat(&self) -> bool {
        self.grammar == Grammar::Page && self.rounds < ROUNDS
    }

    pub fn accept(&mut self, id: Operation, mut names: References) -> Result<(), Error> {
        if self.pending != Some(id) {
            return Err(Error::Unauthorized);
        }
        if self.rounds > 1 && self.complete == 0 {
            // The scan cannot know about a sheet that was left out.
            names.names.retain(|name| !self.seen.contains(name));
        }
        let room = self.grammar.names() - self.seen.len();
        // Sheets already used some of the places. The scan cannot know
        // about one that was left out, so drop surplus pictures here.
        if self.complete == 0 && names.names.len() > room {
            return Err(Error::Limit);
        }
        let mut additions = BTreeSet::new();
        for name in &names.names {
            if !self.grammar.names_resource(name)
                || self.seen.contains(name)
                || !additions.insert(name.clone())
            {
                return Err(Error::Malformed);
            }
        }
        names.names.truncate(room);
        additions.retain(|name| names.names.contains(name));
        self.seen.append(&mut additions);
        self.pending = None;
        self.complete += 1;
        self.outstanding = names.names.into();
        Ok(())
    }

    pub fn next_name(&self) -> Option<&str> {
        self.outstanding.front().map(String::as_str)
    }

    /// What follows the next name, in order and at most `count` of them.
    pub fn later_names(&self, count: usize) -> Vec<String> {
        let later = self.outstanding.iter().skip(1);
        later.take(count).cloned().collect()
    }

    pub fn omit(&mut self, name: &str) -> Result<(), Error> {
        if self.next_name() != Some(name) {
            return Err(Error::Unauthorized);
        }
        self.outstanding.pop_front();
        Ok(())
    }

    pub fn admit(&self, name: &str, media: MediaType, bytes: Vec<u8>) -> Result<Resource, Error> {
        if self.next_name() != Some(name) {
            return Err(Error::Unauthorized);
        }
        // Check declared subtype while still available. The raster format
        // intentionally distinguishes just image bytes from stylesheet text.
        Ok(match (self.complete, media) {
            (1, MediaType::Css) if bytes.len() <= self.grammar.sheet() => {
                Resource::Sheet(String::from_utf8(bytes).map_err(|_| Error::Malformed)?)
            }
            (2, MediaType::Png) if bytes.starts_with(b"\x89PNG\r\n\x1a\n") => {
                Resource::Image(bytes)
            }
            (2, MediaType::Jpeg) if bytes.starts_with(&[255, 216, 255]) => Resource::Image(bytes),
            (2, MediaType::Gif) if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") => {
                Resource::Image(bytes)
            }
            // The decoder inside the sealed renderer judges the markup.
            (2, MediaType::Svg | MediaType::Webp) if self.grammar == Grammar::Page => {
                Resource::Image(bytes)
            }
            _ => return Err(Error::Malformed),
        })
    }

    pub fn finish(&self) -> Result<(), Error> {
        if self.complete != 2 || !self.outstanding.is_empty() {
            return Err(Error::Unauthorized);
        }
        Ok(())
    }
}
