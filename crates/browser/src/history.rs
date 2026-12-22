use crate::site::Page;

#[derive(Clone)]
pub struct Entry {
    pub page: Page,
    pub scroll: f64,
}

pub struct Navigation {
    pub entry: Entry,
    movement: Movement,
}

enum Movement {
    Back,
    Forward,
    Append,
    Replace,
}

impl Navigation {
    pub fn restoring(&self) -> bool {
        matches!(self.movement, Movement::Back | Movement::Forward)
    }
}

pub struct History {
    past: Vec<Entry>,
    pub current: Entry,
    future: Vec<Entry>,
}

impl History {
    pub fn new(page: Page) -> Self {
        Self {
            past: vec![],
            current: Entry { page, scroll: 0. },
            future: vec![],
        }
    }

    pub fn back(&self) -> Option<Navigation> {
        Some(Navigation {
            entry: self.past.last()?.clone(),
            movement: Movement::Back,
        })
    }

    pub fn forward(&self) -> Option<Navigation> {
        Some(Navigation {
            entry: self.future.last()?.clone(),
            movement: Movement::Forward,
        })
    }

    pub fn plan(&self, target: &str) -> Result<Navigation, &'static str> {
        let page = self.current.page.resolve(target)?;
        let movement = if page.url == self.current.page.url {
            Movement::Replace
        } else {
            Movement::Append
        };
        Ok(Navigation {
            entry: Entry { page, scroll: 0. },
            movement,
        })
    }

    pub fn commit(&mut self, navigation: Navigation, scroll: f64) {
        // Navigation is synchronous. Only consume a history entry once its
        // destination has a usable scene, so a failed load preserves both stacks.
        let previous = std::mem::replace(&mut self.current, navigation.entry);
        self.current.scroll = scroll;
        match navigation.movement {
            Movement::Back => {
                self.past.pop();
                self.future.push(previous);
            }
            Movement::Forward => {
                self.future.pop();
                self.past.push(previous);
            }
            Movement::Append => {
                self.future.clear();
                self.past.push(previous);
            }
            Movement::Replace => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn travel_restores_each_position_and_preserves_forward_on_failure() {
        let mut history = History::new(Page::home());
        history.current.scroll = 47.;
        let next = history.plan("guide.html").unwrap();
        history.commit(next, 24.);
        history.commit(history.back().unwrap(), 47.);
        assert_eq!(history.current.scroll, 47.);
        assert_eq!(history.forward().unwrap().entry.scroll, 24.);
        assert!(history.plan("https://example.com").is_err());
        assert!(history.forward().is_some());
        let branch = history.plan("#navigation").unwrap();
        history.commit(branch, 81.);
        assert!(history.forward().is_none());
        assert_eq!(history.current.page.url.fragment(), Some("navigation"));
        assert_eq!(history.back().unwrap().entry.scroll, 47.);
    }

    #[test]
    fn duplicate_navigation_does_not_add_entries() {
        let mut history = History::new(Page::home());
        history.commit(history.plan("index.html").unwrap(), 0.);
        assert!(history.back().is_none());
        assert!(history.forward().is_none());
    }
}
