use super::*;
use engine::css::{self, Computed};
use engine::html::{NodeId, NodeKind};
use engine::image::Images;
use engine::styled::{self, Picture};
use std::collections::HashMap;

mod restore;
pub(super) use restore::PreviousLayout;

#[derive(Default)]
pub(super) struct Assets {
    fixture: Option<&'static str>,
    styles: Option<HashMap<NodeId, Computed>>,
    width_dependent: bool,
    pictures: HashMap<NodeId, Picture>,
    pub images: Images,
}

fn styles_for_width(page: &Page, doc: &Document, width: f64) -> (HashMap<NodeId, Computed>, bool) {
    #[cfg(test)]
    work::CASCADES.set(work::CASCADES.get() + 1);
    css::compute_for_width(
        doc,
        &|href| page.sheet(href),
        css::InlinePolicy::default(),
        width,
    )
}

impl Assets {
    pub fn prepare(page: &Page, doc: &Document, width: f64) -> Self {
        let mut assets = Self {
            fixture: restore::fixture_key(page),
            ..Self::default()
        };
        if !page.styled() {
            return assets;
        }
        let (styles, width_dependent) = styles_for_width(page, doc, width);
        let mut decoded = HashMap::new();
        let mut pending = vec![doc.root()];
        while let Some(id) = pending.pop() {
            let Some(node) = doc.get(id) else { continue };
            // A later width can reveal a hidden ancestor. Prepare those
            // bundled images here so reflow never decodes on the UI thread.
            if !width_dependent
                && styles
                    .get(&id)
                    .is_some_and(|style| style.display == css::Display::None)
            {
                continue;
            }
            // Nothing inside a drawing paints, so nothing there is decoded.
            if matches!(node.kind, NodeKind::Foreign { .. }) {
                continue;
            }
            pending.extend(node.children.iter().rev());
            let NodeKind::Element { name, attributes } = &node.kind else {
                continue;
            };
            if name != "img" {
                continue;
            }
            let Some(bytes) = attributes.get("src").and_then(|src| page.image(src)) else {
                continue;
            };
            // Sum pixels once for repeated references to a bundled resource.
            // Decode failures remain local to the image and preserve alt text.
            let picture = decoded.entry(bytes).or_insert_with(|| {
                #[cfg(test)]
                work::DECODES.set(work::DECODES.get() + 1);
                // A transient decode failure must not become a cached omission.
                let Ok(index) = assets.images.decode(bytes) else {
                    assets.fixture = None;
                    return None;
                };
                let image = assets.images.get(index)?;
                Some(Picture {
                    index,
                    width: image.width,
                    height: image.height,
                })
            });
            if let Some(picture) = picture {
                assets.pictures.insert(id, *picture);
            }
        }
        assets.styles = Some(styles);
        assets.width_dependent = width_dependent;
        assets
    }

    pub fn reflow(
        &mut self,
        page: &Page,
        doc: &Document,
        width: f64,
        measure: Measure<'_>,
    ) -> Scene {
        // The document and sheets are immutable. A query that misses at
        // this width still requires reevaluation on the next width change.
        if self.width_dependent {
            self.styles = Some(styles_for_width(page, doc, width).0);
        }
        self.render(doc, width, measure)
    }

    pub fn render(&self, doc: &Document, width: f64, measure: Measure<'_>) -> Scene {
        #[cfg(test)]
        work::LAYOUTS.set(work::LAYOUTS.get() + 1);
        match &self.styles {
            Some(styles) => styled::with_images(doc, styles, width, measure, &|id| {
                self.pictures.get(&id).copied()
            }),
            None => layout(doc, width, measure),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::Navigation;

    #[test]
    fn ordinary_reflow_retains_styles_and_pixels_and_skips_hidden_images() {
        let mut page = Page::home().destination(crate::site::COLOR).unwrap();
        page.html = br#"<img style="display:none" src="pattern.jpg">
            <a href="guide.html"><img src="pattern.png" style="width:50%"></a>"#;
        let measure = |_: &str, _: Font| 10.;
        let mut reader = Reader::new().unwrap();
        reader.event("resize", 320., 240., &measure);
        let ticket = reader.provision(Navigation::append(page)).unwrap();
        let job = reader.dispatch(ticket, None).unwrap();
        assert!(reader.commit(job.prepare(&measure).unwrap(), &measure));
        reader.event("next", 0., 0., &measure);

        // Compare addresses within one document to catch replacement even
        // when recomputation would produce the same style and pixel values.
        let styles = reader.assets.styles.as_ref().unwrap();
        let (&id, style) = styles.iter().next().unwrap();
        let original = std::ptr::from_ref(style);
        let pixels = reader.images().get(0).unwrap().rgba.as_ptr();
        let link = reader.scene.link_bounds(0).unwrap();
        for (action, width) in [("resize", 800.), ("zoom-in", 0.)] {
            reader.event(action, width, 240., &measure);
            let current = &reader.assets.styles.as_ref().unwrap()[&id];
            assert_eq!(std::ptr::from_ref(current), original);
            assert_eq!(reader.images().get(0).unwrap().rgba.as_ptr(), pixels);
            assert!(reader.images().get(1).is_none());
            assert!(reader.scene.link_bounds(0).unwrap().width > link.width);
            assert_eq!(reader.snapshot().focus, Some(0));
        }
    }
}

#[cfg(test)]
mod work;
