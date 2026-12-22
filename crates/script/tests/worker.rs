mod supervisor;

#[test]
fn guarded_scripts() {
    supervisor::exercise(env!("CARGO_BIN_EXE_script-worker").as_ref());
}
