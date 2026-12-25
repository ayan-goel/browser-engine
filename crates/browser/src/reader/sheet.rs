use super::{Assets, Measure, Reader, html};
use crate::site::Page;
use engine::image::Images;
use engine::layout::Scene;

/// Bounds a copy made on the main thread. A larger page keeps its title
/// in the tab column and no picture.
const MAX_ITEMS: usize = 20_000;
const MAX_TEXT: usize = 1 << 20;
const MAX_IMAGES: usize = 4 << 20;

/// A finished layout that no longer belongs to a tab.
pub(crate) struct Sheet {
    pub scene: Scene,
    pub images: Images,
    /// Layout width in CSS pixels.
    pub width: f64,
}

impl Reader {
    /// Copy the layout on screen. Nothing is read, parsed or laid out again,
    /// so a miniature cannot cause a load or show another version.
    pub(crate) fn sheet(&self) -> Option<Sheet> {
        let scene = &self.scene;
        let text: usize = scene.runs.iter().map(|run| run.text.len()).sum();
        let width = self.viewport.width();
        let fits = scene.items.len().max(scene.runs.len()) <= MAX_ITEMS
            && text <= MAX_TEXT
            && self.assets.images.live_bytes() <= MAX_IMAGES;
        (fits && width > 0.).then(|| Sheet {
            scene: scene.clone(),
            images: self.assets.images.clone(),
            width,
        })
    }
}

/// Lay out one page that ships inside the browser, for the new tab page.
/// This is compiled content with no request, history entry or visit.
pub(crate) fn bundled(page: &Page, width: f64, measure: Measure<'_>) -> Option<Sheet> {
    let doc = html::parse([page.html], None).ok()?;
    let assets = Assets::prepare(page, &doc, width);
    let scene = assets.render(&doc, width, measure);
    Some(Sheet {
        scene,
        images: assets.images,
        width,
    })
}

impl Sheet {
    /// Count the visible characters above a line. Wrapping moves lines but
    /// never this count, so it finds one paragraph at two different widths.
    pub fn characters_above(&self, y: f64) -> usize {
        self.scene
            .runs
            .iter()
            .filter(|run| run.y + run.height <= y)
            .map(|run| run.text.chars().filter(|c| !c.is_whitespace()).count())
            .sum()
    }

    /// Move a mark off any line of text that it would strike through, into
    /// the space before the next line.
    pub fn gap(&self, y: f64) -> f64 {
        let runs = &self.scene.runs;
        let struck = runs
            .iter()
            .filter(|run| run.y < y && y < run.y + run.height);
        let Some(end) = struck.map(|run| run.y + run.height).reduce(f64::max) else {
            return y;
        };
        let tops = runs.iter().map(|run| run.y).filter(|&top| top >= end);
        let next = tops.fold(self.scene.height, f64::min);
        end + ((next - end) / 2.).clamp(0., 6.)
    }
}
