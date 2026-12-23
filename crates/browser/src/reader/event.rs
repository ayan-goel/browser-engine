use super::{Measure, NodeId, Page, Reader, navigation::Ticket};
use crate::entry;
use crate::history::Navigation;

impl Reader {
    #[cfg(test)]
    pub fn event(&mut self, action: &str, a: f64, b: f64, measure: Measure<'_>) {
        if let Some(id) = self.begin(self.document(), action, a, b, measure)
            && let Some(job) = self.dispatch(id, None)
            && let Some(result) = job.prepare(measure)
        {
            self.commit(result, measure);
        }
    }

    /// Pass the document captured at input time. Queue the returned ticket
    /// for dispatch, never a command to be resolved against a later document.
    pub(crate) fn begin(
        &mut self,
        source: NodeId,
        action: &str,
        a: f64,
        b: f64,
        measure: Measure<'_>,
    ) -> Option<Ticket> {
        if self.document() != source {
            return None;
        }
        // A failure for the displayed document cannot retire a replacement.
        // Loading failures must carry their own ticket through fail().
        if action == "renderer-failed" {
            if self.pending.is_none() {
                self.failure = None;
                self.error = Some("Page rendering stopped. Reload to try again.".into());
            }
            return None;
        }
        if let Some(token) = action.strip_prefix("retry:") {
            return self.retry(token.parse().ok()?);
        }
        // Showing a failure banner resizes the view. Geometry changes must
        // not dismiss the message that triggered them.
        if action != "resize" {
            self.error = None;
            self.failure = None;
        }
        if !a.is_finite() || !b.is_finite() {
            self.failure = None;
            self.error = Some("Invalid viewport coordinates.".into());
            return None;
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
                // The scene applies scroll per item. Adding it before hit
                // testing would activate the document behind a fixed box.
                let (x, y) = self.viewport.point(a, b)?;
                self.focus = self
                    .scene
                    .hit_test_scrolled(x, y, self.history.current.scroll);
                self.follow()
            }
            "activate" => self.follow(),
            "home" => self.history.plan(Page::home().url.as_str()).ok(),
            "back" => self.history.back(),
            "forward" => self.history.forward(),
            "reload" => Some(self.history.reload()),
            "stop" => {
                if let Some((id, _)) = self.pending() {
                    self.cancel(id);
                }
                None
            }
            _ if action.starts_with("open:") => {
                let text = &action["open:".len()..];
                let page = entry::reader_page(&self.history.current.page, text);
                self.admit(page.map(Navigation::append))
            }
            _ => {
                self.error = Some("Unknown reader command or invalid dimensions.".into());
                None
            }
        };
        self.provision(destination?)
    }

    fn follow(&mut self) -> Option<Navigation> {
        let target = self.scene.links.get(self.focus?)?;
        self.admit(self.history.plan(target))
    }

    fn admit(&mut self, plan: Result<Navigation, &'static str>) -> Option<Navigation> {
        // Even a denied submission supersedes the last navigation. A delayed
        // success must not dismiss the denial or overwrite the visible page.
        self.pending = None;
        match plan {
            Ok(nav) => Some(nav),
            Err(reason) => {
                self.error = Some(reason.to_owned());
                None
            }
        }
    }
}
