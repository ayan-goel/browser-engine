use super::{Actions, Capability, Document, Error, Phase, Prompt};

/// The trusted chooser has two synthetic samples. It cannot receive a path.
#[derive(Clone, Copy)]
pub enum Sample {
    Note,
    List,
}

pub struct Upload {
    pub name: &'static str,
    pub bytes: &'static [u8],
}

impl Actions {
    /// None represents dismissal. Even dismissal spends the chooser grant.
    pub fn choose(
        &mut self,
        document: &Document,
        prompt: &Prompt,
        selected: Option<Sample>,
    ) -> Result<(), Error> {
        let mut request = self.consume(document, prompt, Capability::ChooseUpload)?;
        request.phase = Phase::Chosen(selected.ok_or(Error::Cancelled)?);
        self.pending = Some(request);
        Ok(())
    }

    pub fn take_upload(&mut self, document: &Document, prompt: &Prompt) -> Result<Upload, Error> {
        // Keep the selection revocable until delivery. A consumer cannot
        // enumerate siblings or supply a different name at read time.
        let Phase::Chosen(sample) = self.current(document, prompt)?.phase else {
            return Err(Error::Unapproved);
        };
        self.pending = None;
        Ok(match sample {
            Sample::Note => Upload {
                name: "note.txt",
                bytes: b"One note",
            },
            Sample::List => Upload {
                name: "list.txt",
                bytes: b"A\nB\n",
            },
        })
    }
}
