// Keep the same two-second watchdog and silence requirement as the other
// compiled cases. No argument or session input can supply a keystroke.
#[allow(dead_code)]
mod supervisor;

#[test]
fn synthetic_key_events() {
    let worker = env!("CARGO_BIN_EXE_script-worker").as_ref();
    for (args, expected) in [
        (&["session", "key-events"][..], 2),
        (&["key-events", "extra"][..], 2),
        (&["key-events"][..], 0),
    ] {
        assert_eq!(
            supervisor::run(worker, args),
            supervisor::Outcome::Code(expected),
            "{args:?}"
        );
    }
}
