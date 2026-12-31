#![forbid(unsafe_code)]
use crate::Scale;
use crate::surface::rows;
use resources::Url;

/// Each URL can hold 8 KiB. Dropping the oldest entries bounds one tab to
/// about 2 MiB without affecting any realistic use of Back.
const MAX_ENTRIES: usize = 256;

#[derive(Clone)]
pub(crate) struct Entry {
    pub url: Url,
    pub scroll: u32,
    pub submitted: bool,
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum Movement {
    Back,
    Forward,
    Append,
    Reload,
}

/// A destination together with how it will change history. Applied only on
/// commit, so a failed or stopped load leaves both stacks as they were.
#[derive(Clone)]
pub(crate) struct Plan {
    pub entry: Entry,
    pub movement: Movement,
}

#[derive(Default)]
pub(crate) struct History {
    past: Vec<Entry>,
    pub current: Option<Entry>,
    future: Vec<Entry>,
}

impl History {
    pub fn append(url: Url) -> Plan {
        Plan {
            entry: Entry {
                url,
                scroll: 0,
                submitted: false,
            },
            movement: Movement::Append,
        }
    }

    pub fn back(&self) -> Option<Plan> {
        Self::plan(self.past.last(), Movement::Back)
    }

    pub fn forward(&self) -> Option<Plan> {
        Self::plan(self.future.last(), Movement::Forward)
    }

    pub fn reload(&self) -> Option<Plan> {
        Self::plan(
            self.current.as_ref().filter(|e| !e.submitted),
            Movement::Reload,
        )
    }

    fn plan(entry: Option<&Entry>, movement: Movement) -> Option<Plan> {
        Some(Plan {
            entry: entry?.clone(),
            movement,
        })
    }

    pub fn commit(&mut self, plan: Plan) {
        match plan.movement {
            Movement::Back => drop(self.past.pop()),
            Movement::Forward => drop(self.future.pop()),
            Movement::Append | Movement::Reload => {}
        }
        // Compare the final address. A redirect back to the visible page or
        // a repeated read must not add a copy or lose the forward entries.
        let previous = self.current.replace(plan.entry);
        let Some(previous) = previous.filter(|p| Some(&p.url) != self.address()) else {
            return;
        };
        // Branching drops the old future even when the page being left
        // cannot be replayed. Stripping its query would invent a new GET.
        if plan.movement == Movement::Append {
            self.future.clear();
        }
        if previous.submitted || previous.url.request_target().contains('?') {
            return;
        }
        match plan.movement {
            Movement::Back => self.future.push(previous),
            Movement::Forward | Movement::Append => self.past.push(previous),
            // A redirected reload replaces the entry it reloaded.
            Movement::Reload => {}
        }
        if self.past.len() > MAX_ENTRIES {
            self.past.remove(0);
        }
    }

    /// Whether Back or Forward can still reach this document.
    pub fn leads_to(&self, url: &Url) -> bool {
        let mut all = self.past.iter().chain(&self.future);
        all.any(|entry| entry.url.document_key() == url.document_key())
    }

    /// Every kept position follows the caller to a new density.
    pub fn rescale(&mut self, from: Scale, to: Scale) {
        let all = self.past.iter_mut().chain(&mut self.current);
        for entry in all.chain(&mut self.future) {
            entry.scroll = rows(entry.scroll, from, to);
        }
    }

    pub fn address(&self) -> Option<&Url> {
        self.current.as_ref().map(|entry| &entry.url)
    }
}

#[test]
fn the_oldest_entry_leaves_first() {
    let mut history = History::default();
    for n in 0..MAX_ENTRIES + 3 {
        let url = Url::parse(&format!("https://fixture.test/{n}")).unwrap();
        history.commit(History::append(url));
    }
    assert_eq!(history.past.len(), MAX_ENTRIES);
    assert_eq!(history.past[0].url.request_target(), "/2");
}

#[test]
fn a_redirected_reload_cannot_restore_a_query_from_either_stack() {
    for movement in [Movement::Forward, Movement::Back, Movement::Append] {
        let mut history = History::default();
        let url = |path| Url::parse(&format!("https://fixture.test/{path}")).unwrap();
        for path in ["a%3Fb", "b", "c#fragment?"] {
            history.commit(History::append(url(path)));
        }
        history.commit(history.back().unwrap());
        history.commit(Plan {
            entry: Entry {
                url: url("b?q=1"),
                scroll: 0,
                submitted: false,
            },
            movement: Movement::Reload,
        });
        assert_eq!(history.past.len(), 1);
        assert_eq!(history.future.len(), 1);
        match movement {
            Movement::Forward => history.commit(history.forward().unwrap()),
            Movement::Back => history.commit(history.back().unwrap()),
            Movement::Append => history.commit(History::append(url("new"))),
            Movement::Reload => unreachable!(),
        }
        assert_eq!(history.past.len(), usize::from(movement != Movement::Back));
        assert_eq!(
            history.future.len(),
            usize::from(movement == Movement::Back)
        );
    }
}
