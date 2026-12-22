use super::{Actions, Error, Mode, Origin, Rc};
use crate::site::Page;

struct Context {
    mode: Mode,
    origin: Origin,
}

#[derive(Clone)]
pub struct Document(Rc<Context>);

impl PartialEq for Document {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Document {
    fn new(mode: Mode, committed: &str) -> Result<Self, Error> {
        // Reuse the reader's document allowlist. Only an already committed
        // absolute address is eligible, never a draft or relative reference.
        let page = Page::home()
            .resolve(committed)
            .map_err(|_| Error::Unsupported)?;
        if page.url.as_str() != committed {
            return Err(Error::Unsupported);
        }
        Ok(Self(Rc::new(Context {
            mode,
            origin: page.url.origin().clone(),
        })))
    }

    pub(super) fn mode(&self) -> Mode {
        self.0.mode
    }

    pub(super) fn origin(&self) -> &Origin {
        &self.0.origin
    }
}

impl Actions {
    pub fn open(&mut self, mode: Mode, committed: &str) -> Result<Document, Error> {
        // Bound retained contexts and the linear scan for stale handles at
        // the same scale as one fixture restore set. Never evict a live tab.
        if self.documents.len() >= 16 {
            return Err(Error::Limit);
        }
        let document = Document::new(mode, committed)?;
        self.documents.push(document.clone());
        Ok(document)
    }

    /// Pass None when the shell loses foreground focus.
    pub fn select(&mut self, document: Option<&Document>) -> Result<(), Error> {
        if let Some(doc) = document {
            self.index(doc)?;
        }
        if self.foreground.as_ref() != document {
            self.pending = None;
            self.foreground = document.cloned();
        }
        Ok(())
    }

    pub fn stop(&mut self, document: &Document) -> Result<(), Error> {
        self.retire(document).map(|_| ())
    }

    fn retire(&mut self, document: &Document) -> Result<usize, Error> {
        let index = self.index(document)?;
        if self.foreground.as_ref() == Some(document) {
            self.pending = None;
        }
        Ok(index)
    }

    pub fn navigate(&mut self, document: &Document, address: &str) -> Result<Document, Error> {
        // Failed navigation retains the old commit but cancels its intent.
        // Even same-address reloads must issue a fresh document identity.
        let index = self.retire(document)?;
        let next = Document::new(document.mode(), address)?;
        if self.foreground.as_ref() == Some(document) {
            self.foreground = Some(next.clone());
        }
        self.documents[index] = next.clone();
        Ok(next)
    }

    pub fn close(&mut self, document: &Document) -> Result<(), Error> {
        let index = self.index(document)?;
        if self.foreground.as_ref() == Some(document) {
            self.select(None)?;
        }
        self.documents.swap_remove(index);
        // A surviving prompt handle must never keep a private shelf alive.
        // Only live private contexts count toward the session lifetime.
        if document.mode() == Mode::Private
            && !self.documents.iter().any(|doc| doc.mode() == Mode::Private)
        {
            self.downloads.entries_mut(Mode::Private).clear();
        }
        Ok(())
    }

    fn index(&self, document: &Document) -> Result<usize, Error> {
        self.documents
            .iter()
            .position(|doc| doc == document)
            .ok_or(Error::Stale)
    }

    pub(super) fn require_foreground(&self, document: &Document) -> Result<(), Error> {
        self.index(document)?;
        if self.foreground.as_ref() != Some(document) {
            return Err(Error::Background);
        }
        Ok(())
    }
}
