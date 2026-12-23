use super::*;
use crate::site::{COLOR, GUIDE, HOME};
use std::mem;

pub(in crate::reader) struct PreviousLayout {
    doc: Document,
    assets: Assets,
    scene: Scene,
    width: f64,
}

// INVARIANT: Never retain an address, fragment or alternate input under a
// familiar name. Only these immutable documents have fixed resource lookups.
pub(super) fn fixture_key(page: &Page) -> Option<&'static str> {
    let key = [HOME, GUIDE, COLOR]
        .into_iter()
        .find(|&key| key == page.url.document_key())?;
    let bundled = Page::from_url(page.url.clone()).ok()?;
    (page.html == bundled.html).then_some(key)
}

impl Reader {
    pub(in crate::reader) fn replace_layout(
        &mut self,
        doc: Document,
        assets: Assets,
        scene: Scene,
        retain: bool,
    ) {
        let width = self.viewport.width();
        let doc = mem::replace(&mut self.doc, doc);
        let assets = mem::replace(&mut self.assets, assets);
        let scene = mem::replace(&mut self.scene, scene);
        // A newly constructed reader has no layout until its first resize.
        if retain
            && width > 0.
            && assets.fixture == Some(self.history.current.page.url.document_key())
        {
            self.previous = Some(Box::new(PreviousLayout {
                doc,
                assets,
                scene,
                width,
            }));
        }
    }
}

impl PreviousLayout {
    pub(in crate::reader) fn restore(
        mut self,
        page: &Page,
        doc: &Document,
        width: f64,
        measure: Measure<'_>,
    ) -> Option<(Assets, Scene)> {
        if self.assets.fixture? != fixture_key(page)? {
            return None;
        }
        self.assets.rebind(&self.doc, doc)?;
        // Finished scenes have no DOM handles. A width change still needs
        // the ordinary media check and a new layout from the rebound assets.
        if width != self.width {
            self.scene = self.assets.reflow(page, doc, width, measure);
        }
        Some((self.assets, self.scene))
    }
}

impl Assets {
    fn rebind(&mut self, old: &Document, new: &Document) -> Option<()> {
        let Some(styles) = &mut self.styles else {
            return Some(());
        };
        // INVARIANT: Node handles never cross parses. Pair the two immutable
        // trees in child order and move values to fresh keys. A mismatch
        // discards the entire candidate before it can affect the reader.
        let mut pending = vec![(old.root(), new.root())];
        while let Some((from, to)) = pending.pop() {
            let a = old.get(from)?;
            let b = new.get(to)?;
            if a.kind != b.kind || a.children.len() != b.children.len() {
                return None;
            }
            pending.extend(a.children.iter().copied().zip(b.children.iter().copied()));
            if let Some(style) = styles.remove(&from) {
                styles.insert(to, style);
            }
            if let Some(picture) = self.pictures.remove(&from) {
                self.pictures.insert(to, picture);
            }
        }
        Some(())
    }
}
