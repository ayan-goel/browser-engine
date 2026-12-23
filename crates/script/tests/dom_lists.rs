// Reuse the supervisor's silence and deadline checks for this case alone.
#[allow(dead_code)]
mod supervisor;

#[test]
fn compiled_dom_lists_only() {
    use supervisor::{Outcome::Code, run};
    let worker = env!("CARGO_BIN_EXE_script-worker").as_ref();
    assert_eq!(run(worker, &["session", "dom-lists"]), Code(2));
    assert_eq!(run(worker, &["dom-lists", "extra"]), Code(2));
    assert_eq!(run(worker, &["dom-lists"]), Code(0));
}
