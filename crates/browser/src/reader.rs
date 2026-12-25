mod event;
pub(crate) mod navigation;
use navigation::Pending;
mod resources;
use resources::Assets;
mod title;
use title::document_title;
pub(crate) mod sheet;
mod viewport;
use crate::history::History;
use crate::site::Page;
use engine::html::{self, Document, NodeId};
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
    pub(crate) failed_address: Option<&'a str>,
    pub(crate) retry: u64,
}

pub struct Reader {
    tab: NodeId,
    generation: u64,
    pending: Option<Pending>,
    history: History,
    doc: Document,
    assets: Assets,
    previous: Option<Box<resources::PreviousLayout>>,
    // Redirects can issue multiple fixture requests before one parse.
    // A reused fragment commits history without requesting any document.
    #[cfg(any(test, feature = "navigation-probe"))]
    requests: usize,
    #[cfg(test)]
    parses: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    #[cfg(any(test, feature = "navigation-probe"))]
    commits: usize,
    title: String,
    scene: Scene,
    viewport: Viewport,
    focus: Option<usize>,
    error: Option<String>,
    failure: Option<navigation::FailedRead>,
}

impl Reader {
    pub fn new() -> Result<Self, html::ParseError> {
        let page = Page::home();
        let doc = html::parse([page.html], None)?;
        let viewport = Viewport::default();
        Ok(Self {
            #[cfg(any(test, feature = "navigation-probe"))]
            requests: 0,
            #[cfg(test)]
            parses: Default::default(),
            #[cfg(any(test, feature = "navigation-probe"))]
            commits: 0,
            // The first root is process-unique even after its DOM is dropped.
            // Keep it as the tab key across all later document replacements.
            tab: doc.root(),
            generation: 0,
            pending: None,
            previous: None,
            assets: Assets::prepare(&page, &doc, viewport.width()),
            history: History::new(page),
            title: document_title(&doc),
            doc,
            scene: Scene::default(),
            viewport,
            focus: None,
            error: None,
            failure: None,
        })
    }

    #[cfg(test)]
    fn navigation_counts(&self) -> (usize, usize) {
        (
            self.parses.load(std::sync::atomic::Ordering::Relaxed),
            self.commits,
        )
    }

    #[cfg(any(test, feature = "navigation-probe"))]
    pub(crate) fn fixture_counts(&self) -> (usize, usize) {
        (self.requests, self.commits)
    }

    pub(crate) fn history_contains(&self, key: &str) -> bool {
        self.history.contains(key)
    }

    pub fn document(&self) -> NodeId {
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
            failed_address: self.failure.as_ref().map(|f| f.address.as_str()),
            retry: self.failure.as_ref().map_or(0, |f| f.retry),
        }
    }

    fn refresh(&mut self, reflow: bool, measure: Measure<'_>) {
        if reflow {
            let scene = self.assets.reflow(
                &self.history.current.page,
                &self.doc,
                self.viewport.width(),
                measure,
            );
            // INVARIANT: Reflow compacts visible links. A surviving index
            // can now name another destination, even with the same count.
            if self.focus.is_some() && scene.links != self.scene.links {
                self.focus = None;
            }
            self.scene = scene;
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
        if let Some(run) = self.scene.link_scroll_target(index) {
            let top = self.history.current.scroll;
            if run.y < top || run.y + run.height > top + self.viewport.height() {
                self.scroll_to(run.y - self.viewport.height() * 0.25);
            }
        }
    }

    fn scroll_to(&mut self, y: f64) {
        self.history.current.scroll =
            y.clamp(0., (self.scene.height - self.viewport.height()).max(0.));
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod color_tests;

#[cfg(test)]
mod acceptance;

#[cfg(test)]
mod provisional;

#[cfg(test)]
mod fixed_tests;

#[cfg(test)]
mod width_tests;
