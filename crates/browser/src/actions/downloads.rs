use super::{Actions, Capability, Document, Error, Mode, Phase, Prompt, Trigger};

#[derive(Debug, PartialEq, Eq)]
pub struct Progress {
    pub received: usize,
    pub total: usize,
}

pub(super) struct Stage {
    name: String,
    bytes: Vec<u8>,
    total: usize,
}

/// A completed synthetic item has no open, execute or remove-quarantine
/// operation. Reveal exposes only its metadata to the shell.
pub struct Quarantined {
    name: String,
    bytes: Vec<u8>,
}

impl Quarantined {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn size(&self) -> usize {
        self.bytes.len()
    }
}

#[derive(Default)]
pub(super) struct Shelf {
    normal: Vec<Quarantined>,
    private: Vec<Quarantined>,
}

impl Shelf {
    pub(super) fn entries_mut(&mut self, mode: Mode) -> &mut Vec<Quarantined> {
        match mode {
            Mode::Normal => &mut self.normal,
            Mode::Private => &mut self.private,
        }
    }

    fn entries(&self, mode: Mode) -> &[Quarantined] {
        match mode {
            Mode::Normal => &self.normal,
            Mode::Private => &self.private,
        }
    }

    fn find(&self, mode: Mode, name: &str) -> Option<&Quarantined> {
        self.entries(mode)
            .iter()
            .find(|item| item.name.eq_ignore_ascii_case(name))
    }
}

fn check_name(name: &str) -> Result<(), Error> {
    // INVARIANT: Reject ambiguity instead of rewriting a chosen destination.
    // The restricted stem excludes separators, hidden names and extra suffixes.
    if !(5..=64).contains(&name.len()) || !name.as_bytes()[0].is_ascii_alphanumeric() {
        return Err(Error::UnsafeName);
    }
    let (stem, extension) = name.split_once('.').ok_or(Error::UnsafeName)?;
    if !extension.eq_ignore_ascii_case("txt")
        || !stem
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    {
        return Err(Error::UnsafeName);
    }
    Ok(())
}

impl Actions {
    /// The shell supplies the exact destination or None on dismissal.
    /// The harness supplies only synthetic lengths and byte chunks.
    pub fn start_download(
        &mut self,
        document: &Document,
        prompt: &Prompt,
        destination: Option<&str>,
        total: usize,
    ) -> Result<Progress, Error> {
        let mut request = self.consume(document, prompt, Capability::Download)?;
        let name = destination.ok_or(Error::Cancelled)?;
        check_name(name)?;
        let mode = document.mode();
        if self.downloads.find(mode, name).is_some() {
            return Err(Error::Collision);
        }
        // Refuse before allocating. Eight items bound retained payload at
        // 512 KiB per mode plus one shared stage. Never evict to make space.
        if total > 64 * 1024 || self.downloads.entries(mode).len() >= 8 {
            return Err(Error::Limit);
        }
        request.phase = Phase::Downloading(Stage {
            name: name.to_owned(),
            bytes: Vec::with_capacity(total),
            total,
        });
        self.pending = Some(request);
        Ok(Progress { received: 0, total })
    }

    pub fn append(
        &mut self,
        document: &Document,
        prompt: &Prompt,
        chunk: &[u8],
    ) -> Result<Progress, Error> {
        let Phase::Downloading(stage) = &mut self.current(document, prompt)?.phase else {
            return Err(Error::Unapproved);
        };
        // Never append the prefix of an oversized chunk. Drop the entire
        // stage and require fresh intent to retry.
        if chunk.len() > stage.total - stage.bytes.len() {
            self.pending = None;
            return Err(Error::SizeMismatch);
        }
        stage.bytes.extend_from_slice(chunk);
        Ok(Progress {
            received: stage.bytes.len(),
            total: stage.total,
        })
    }

    pub fn finish(&mut self, document: &Document, prompt: &Prompt) -> Result<(), Error> {
        let Phase::Downloading(stage) = &mut self.current(document, prompt)?.phase else {
            return Err(Error::Unapproved);
        };
        if stage.bytes.len() != stage.total {
            self.pending = None;
            return Err(Error::SizeMismatch);
        }
        // INVARIANT: A single pending slot serializes all writers from
        // collision check through publication. Clearing retires that slot.
        let item = Quarantined {
            name: std::mem::take(&mut stage.name),
            bytes: std::mem::take(&mut stage.bytes),
        };
        self.pending = None;
        self.downloads.entries_mut(document.mode()).push(item);
        Ok(())
    }

    pub fn reveal(
        &self,
        document: &Document,
        name: &str,
        trigger: Trigger,
    ) -> Result<&Quarantined, Error> {
        self.require_gesture(document, trigger)?;
        check_name(name)?;
        self.downloads
            .find(document.mode(), name)
            .ok_or(Error::Missing)
    }

    pub fn clear_transfers(&mut self, document: &Document, trigger: Trigger) -> Result<(), Error> {
        self.require_gesture(document, trigger)?;
        if self.pending.as_ref().is_some_and(|work| {
            matches!(
                *work.identity,
                Capability::ChooseUpload | Capability::Download
            )
        }) {
            self.pending = None;
        }
        self.downloads.entries_mut(document.mode()).clear();
        Ok(())
    }
}

#[test]
fn quarantine_preserves_chunk_order_and_contents() {
    use crate::site::HOME;

    let mut shell = Actions::default();
    let doc = shell.open(Mode::Normal, HOME).unwrap();
    shell.select(Some(&doc)).unwrap();
    let save = shell
        .prompt(&doc, Capability::Download, Trigger::UserGesture)
        .unwrap();
    shell
        .decide(&doc, &save, super::Decision::AllowOnce)
        .unwrap();
    shell
        .start_download(&doc, &save, Some("test.txt"), 5)
        .unwrap();
    shell.append(&doc, &save, b"ab").unwrap();
    shell.append(&doc, &save, b"cde").unwrap();
    shell.finish(&doc, &save).unwrap();
    let entry = shell
        .reveal(&doc, "test.txt", Trigger::UserGesture)
        .unwrap();
    assert_eq!(entry.bytes, b"abcde");
}
