// Reuse the portable watchdog and silence checks without running the
// supervisor's other fixtures or changing the signed test suite.
#[allow(dead_code)]
mod supervisor;

#[test]
fn virtual_timer_turns() {
    let worker = env!("CARGO_BIN_EXE_script-worker").as_ref();
    assert_eq!(
        supervisor::run(worker, &["timer-turns"]),
        supervisor::Outcome::Code(0)
    );
}
