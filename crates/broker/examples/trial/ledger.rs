//! The exact requests one document may cause, in order.
use super::site::{self, Step};
use resources::broker::Dispatch;

/// Recognizable in a crash report. The owner only sees an abnormal end.
const UNEXPECTED: i32 = 90;

#[derive(Default)]
pub struct Ledger {
    plan: Vec<Step>,
    used: usize,
}

impl Ledger {
    /// INVARIANT: The host, target and role must match the next planned step.
    /// A retry, another destination or a request in another order ends the
    /// process without a reply. The app then reports a lost service and
    /// admits no further page, so no such request can pass unnoticed.
    pub fn next(&mut self, work: &Dispatch) -> Step {
        let target = work.url.request_target();
        if self.used == 0 {
            self.plan = site::plan(target).unwrap_or_default();
        }
        let expected = self.plan.get(self.used).filter(|step| {
            work.url.origin().to_string() == site::ORIGIN
                && step.target == target
                && step.kind == work.kind
        });
        let Some(step) = expected.copied() else {
            std::process::exit(UNEXPECTED);
        };
        self.used += 1;
        step
    }

    /// A fresh query pair for the step that `next` just returned.
    pub fn ids(&self) -> [u16; 2] {
        let last = u16::try_from(self.used * 2).expect("a plan has few steps");
        [last - 1, last]
    }
}
