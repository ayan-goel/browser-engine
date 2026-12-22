mod resources;
use resources::Assets;
mod title;
use title::document_title;
mod viewport;
use crate::history::{History, Navigation};
use crate::site::Page;
use engine::html::{self, Document};
use engine::layout::{Font, Scene, layout};
use viewport::Viewport;

type Measure<'a> = &'a dyn Fn(&str, Font) -> f64;

pub struct Snapshot<'a> {
    pub(crate) url: &'a str,
    pub(crate) title: &'a str,
    pub(crate) scroll: f64,
    pub(crate) zoom: f64,
    pub(crate) focus: Option<usize>,
    pub(crate) can_back: bool,
    pub(crate) can_forward: bool,
    pub(crate) scene: &'a Scene,
    pub(crate) error: Option<&'a str>,
}

pub struct Reader {
    history: History,
    doc: Document,
    assets: Assets,
    // Count document parses and history commits independently. A reused
    // fragment changes history without touching the parser.
    #[cfg(test)]
    navigation_counts: (usize, usize),
    title: String,
    scene: Scene,
    viewport: Viewport,
    focus: Option<usize>,
    error: Option<String>,
}

impl Reader {
    pub fn new() -> Result<Self, html::ParseError> {
        let page = Page::home();
        let doc = html::parse([page.html], None)?;
        Ok(Self {
            #[cfg(test)]
            navigation_counts: (0, 0),
            assets: Assets::prepare(&page, &doc),
            history: History::new(page),
            title: document_title(&doc),
            doc,
            scene: Scene::default(),
            viewport: Viewport::default(),
            focus: None,
            error: None,
        })
    }

    pub fn document(&self) -> engine::html::NodeId {
        self.doc.root()
    }

    pub fn images(&self) -> &engine::image::Images {
        &self.assets.images
    }

    pub fn snapshot(&self) -> Snapshot<'_> {
        Snapshot {
            url: self.history.current.page.url.as_str(),
            title: &self.title,
            scroll: self.history.current.scroll,
            zoom: self.viewport.zoom(),
            focus: self.focus,
            can_back: self.history.back().is_some(),
            can_forward: self.history.forward().is_some(),
            scene: &self.scene,
            error: self.error.as_deref(),
        }
    }

    pub fn event(&mut self, action: &str, a: f64, b: f64, measure: Measure<'_>) {
        // Showing a failure banner resizes the view. Geometry changes must
        // not dismiss the message that triggered them.
        if action != "resize" {
            self.error = None;
        }
        if !a.is_finite() || !b.is_finite() {
            self.error = Some("Invalid viewport coordinates.".into());
            return;
        }
        let destination = match action {
            "resize" if a > 0. && b > 0. => {
                let reflow = self.viewport.resize(a, b);
                self.refresh(reflow, measure);
                None
            }
            "zoom-in" | "zoom-out" | "zoom-reset" => {
                let reflow = self.viewport.adjust(action);
                self.refresh(reflow, measure);
                None
            }
            "scroll" => {
                self.scroll_to(self.history.current.scroll + a / self.viewport.zoom());
                None
            }
            "next" | "previous" => {
                self.move_focus(action == "next");
                None
            }
            "click" => {
                let Some((x, y)) = self.viewport.point(a, b, self.history.current.scroll) else {
                    return;
                };
                self.focus = self.scene.hit_test(x, y);
                self.follow()
            }
            "activate" => self.follow(),
            "home" => self.history.plan(Page::home().url.as_str()).ok(),
            "back" => self.history.back(),
            "forward" => self.history.forward(),
            "reload" => self
                .history
                .plan(self.history.current.page.url.as_str())
                .ok(),
            _ if action.starts_with("open:") => self.plan(&action["open:".len()..]),
            _ => {
                self.error = Some("Unknown reader command or invalid dimensions.".into());
                None
            }
        };
        if let Some(nav) = destination {
            self.navigate(nav, action == "reload", measure);
        }
    }

    fn refresh(&mut self, reflow: bool, measure: Measure<'_>) {
        if reflow {
            self.scene = self
                .assets
                .render(&self.doc, self.viewport.width(), measure);
        }
        self.scroll_to(self.history.current.scroll);
    }

    fn move_focus(&mut self, forward: bool) {
        let count = self.scene.links.len();
        if count == 0 {
            return;
        }
        let index = match (forward, self.focus) {
            (true, None) => 0,
            (false, None | Some(0)) => count - 1,
            (true, Some(i)) => (i + 1) % count,
            (false, Some(i)) => i - 1,
        };
        self.focus = Some(index);
        if let Some(run) = self.scene.link_bounds(index) {
            let top = self.history.current.scroll;
            if run.y < top || run.y + run.height > top + self.viewport.height() {
                self.scroll_to(run.y - self.viewport.height() * 0.25);
            }
        }
    }

    fn follow(&mut self) -> Option<Navigation> {
        let target = self.scene.links.get(self.focus?)?.clone();
        self.plan(&target)
    }

    fn plan(&mut self, target: &str) -> Option<Navigation> {
        // Keep the URL parser from silently normalizing a control character
        // into a different address. Bound draft size before normalization.
        let trimmed = target.trim_matches(' ');
        if trimmed.is_empty() || target.len() > 4096 || target.chars().any(char::is_control) {
            self.error = Some("Invalid reader address.".into());
            return None;
        }
        match self.history.plan(trimmed) {
            Ok(nav) => Some(nav),
            Err(reason) => {
                self.error = Some(reason.to_owned());
                None
            }
        }
    }

    fn scroll_to(&mut self, y: f64) {
        self.history.current.scroll =
            y.clamp(0., (self.scene.height - self.viewport.height()).max(0.));
    }

    fn navigate(&mut self, nav: Navigation, reload: bool, measure: Measure<'_>) {
        let page = &nav.entry.page;
        // Fragment navigation keeps the current document identity and scene.
        // Cross-document changes prepare the replacement before mutating history.
        if reload || !page.same_document(&self.history.current.page) {
            #[cfg(test)]
            {
                self.navigation_counts.0 += 1;
            }
            let doc = match html::parse([page.html], None) {
                Ok(doc) => doc,
                Err(reason) => {
                    self.error = Some(reason.to_string());
                    return;
                }
            };
            let assets = Assets::prepare(page, &doc);
            self.scene = assets.render(&doc, self.viewport.width(), measure);
            self.assets = assets;
            self.title = document_title(&doc);
            self.doc = doc;
        }
        let y = if nav.restoring() {
            nav.entry.scroll
        } else if reload {
            self.history.current.scroll
        } else {
            match page.url.fragment() {
                None | Some("top" | "") => 0.,
                Some(id) => self.scene.anchors.get(id).copied().unwrap_or_default(),
            }
        };
        self.history.commit(nav, y);
        #[cfg(test)]
        {
            self.navigation_counts.1 += 1;
        }
        self.scroll_to(y);
        self.focus = None;
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod color_tests;

#[cfg(test)]
mod acceptance;
