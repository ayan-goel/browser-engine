use crate::history::{History, Navigation};
use crate::site::Page;
use engine::html::{self, Document, NodeKind};
use engine::layout::{Font, Scene, layout};
use serde::Serialize;

type Measure<'a> = &'a dyn Fn(&str, Font) -> f64;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot<'a> {
    url: &'a str,
    title: &'a str,
    scroll: f64,
    focus: Option<usize>,
    can_back: bool,
    can_forward: bool,
    scene: &'a Scene,
    error: Option<&'a str>,
}

pub struct Reader {
    history: History,
    doc: Document,
    title: String,
    scene: Scene,
    width: f64,
    height: f64,
    focus: Option<usize>,
    error: Option<String>,
}

impl Reader {
    pub fn new() -> Result<Self, html::ParseError> {
        let page = Page::home();
        let doc = html::parse([page.html], None)?;
        Ok(Self {
            history: History::new(page),
            title: document_title(&doc),
            doc,
            scene: Scene::default(),
            width: 0.,
            height: 0.,
            focus: None,
            error: None,
        })
    }

    pub fn snapshot(&self) -> Snapshot<'_> {
        Snapshot {
            url: self.history.current.page.url.as_str(),
            title: &self.title,
            scroll: self.history.current.scroll,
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
                if self.width != a {
                    self.width = a;
                    self.scene = layout(&self.doc, a, measure);
                }
                self.height = b;
                self.scroll_to(self.history.current.scroll);
                None
            }
            "scroll" => {
                self.scroll_to(self.history.current.scroll + a);
                None
            }
            "next" | "previous" => {
                self.move_focus(action == "next");
                None
            }
            "click" => {
                // Reject clipped coordinates before converting viewport points
                // to document space. An offscreen link cannot receive a click.
                if !(0.0..self.width).contains(&a) || !(0.0..self.height).contains(&b) {
                    return;
                }
                self.focus = self.scene.hit_test(a, b + self.history.current.scroll);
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
            _ => {
                self.error = Some("Unknown reader command or invalid dimensions.".into());
                None
            }
        };
        if let Some(nav) = destination {
            self.navigate(nav, action == "reload", measure);
        }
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
        if let Some(run) = self.scene.runs.iter().find(|r| r.link == self.focus) {
            let top = self.history.current.scroll;
            if run.y < top || run.y + run.height > top + self.height {
                self.scroll_to(run.y - self.height * 0.25);
            }
        }
    }

    fn follow(&mut self) -> Option<Navigation> {
        let target = self.scene.links.get(self.focus?)?;
        match self.history.plan(target) {
            Ok(nav) => Some(nav),
            Err(reason) => {
                self.error = Some(reason.to_owned());
                None
            }
        }
    }

    fn scroll_to(&mut self, y: f64) {
        self.history.current.scroll = y.clamp(0., (self.scene.height - self.height).max(0.));
    }

    fn navigate(&mut self, nav: Navigation, reload: bool, measure: Measure<'_>) {
        let page = &nav.entry.page;
        // Fragment navigation keeps the current document identity and scene.
        // Cross-document changes prepare the replacement before mutating history.
        if reload || !page.same_document(&self.history.current.page) {
            let doc = match html::parse([page.html], None) {
                Ok(doc) => doc,
                Err(reason) => {
                    self.error = Some(reason.to_string());
                    return;
                }
            };
            self.scene = layout(&doc, self.width, measure);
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
        self.scroll_to(y);
        self.focus = None;
    }
}

fn document_title(doc: &Document) -> String {
    let mut stack = vec![doc.root()];
    while let Some(id) = stack.pop() {
        let Some(node) = doc.get(id) else { continue };
        if let NodeKind::Element { name, .. } = &node.kind
            && name == "title"
        {
            return node
                .children
                .iter()
                .filter_map(|id| match &doc.get(*id)?.kind {
                    NodeKind::Text(text) => Some(text.as_str()),
                    _ => None,
                })
                .collect();
        }
        stack.extend(node.children.iter().rev());
    }
    "Offline reader".into()
}

#[cfg(test)]
mod tests;
