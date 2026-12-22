#[path = "support/color.rs"]
mod color;

#[test]
fn child_matches_in_process_color_page() {
    color::check(std::path::Path::new(env!("CARGO_BIN_EXE_fixture-worker")));
}
