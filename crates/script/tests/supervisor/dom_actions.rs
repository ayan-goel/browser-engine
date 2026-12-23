use super::{Outcome::Code, run};
use std::path::Path;

pub fn check(worker: &Path) {
    // Only the fixed case can run. Neither a session nor an extra argument
    // may supply actions to the document or receive a frame.
    assert_eq!(run(worker, &["session", "dom-actions"]), Code(2));
    assert_eq!(run(worker, &["dom-actions", "extra"]), Code(2));
    assert_eq!(run(worker, &["dom-actions"]), Code(0));
    println!("dom-actions passed");
}
