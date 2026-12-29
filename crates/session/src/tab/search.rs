use super::{Effect, History, Tab, Ticket};
use resources::Search;

impl Tab {
    fn field(&self, ticket: Ticket, x: u16, y: u16) -> Option<Search> {
        // INVARIANT: A pending page cannot inherit an editor or present
        // its own recipient while a different page is still visible.
        if self.closed || self.load.is_some() || !self.search_allowed {
            return None;
        }
        let page = self
            .page
            .as_ref()
            .filter(|p| p.document() == ticket.document)?;
        let hit = page.visible_target(ticket.operation, x, y)?;
        let (field, action) = protocol::search_target(hit)?;
        Search::new(self.address()?, action, field)
    }

    pub fn recipient(&self, ticket: Ticket, x: u16, y: u16) -> Option<String> {
        Some(self.field(ticket, x, y)?.recipient())
    }

    pub(super) fn search(
        &mut self,
        ticket: Ticket,
        x: u16,
        y: u16,
        text: &str,
        out: &mut Vec<Effect>,
    ) {
        let Some(url) = self
            .field(ticket, x, y)
            .and_then(|field| field.destination(text))
        else {
            return;
        };
        // Keep the submission flag through redirects. A query-free
        // landing page does not make the original action replayable.
        let mut plan = History::append(url);
        plan.entry.submitted = true;
        self.travel(Some(plan), out);
    }
}
