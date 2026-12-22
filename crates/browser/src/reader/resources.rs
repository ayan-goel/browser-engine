use super::*;
use engine::css::{self, Computed};
use engine::html::{NodeId, NodeKind};
use engine::image::Images;
use engine::styled::{self, Picture};
use std::collections::HashMap;

#[derive(Default)]
pub(super) struct Assets {
    styles: Option<HashMap<NodeId, Computed>>,
    pictures: HashMap<NodeId, Picture>,
    pub images: Images,
}

impl Assets {
    pub fn prepare(page: &Page, doc: &Document) -> Self {
        let mut assets = Self::default();
        if !page.styled() {
            return assets;
        }
        let styles = css::compute(doc, &|href| page.sheet(href));
        let mut decoded = HashMap::new();
        let mut pending = vec![doc.root()];
        while let Some(id) = pending.pop() {
            let Some(node) = doc.get(id) else { continue };
            if styles
                .get(&id)
                .is_some_and(|style| style.display == css::Display::None)
            {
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
                let index = assets.images.decode(bytes).ok()?;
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
        assets
    }

    pub fn render(&self, doc: &Document, width: f64, measure: Measure<'_>) -> Scene {
        match &self.styles {
            Some(styles) => styled::with_images(doc, styles, width, measure, &|id| {
                self.pictures.get(&id).copied()
            }),
            None => layout(doc, width, measure),
        }
    }
}
