#!/bin/sh
set -eu
# Only a locked local build can become the module. No path from the app,
# a document or the network is passed to the interpreter.
export CARGO_TARGET_DIR="$PWD/target"
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$CARGO_TARGET_DIR/renderer.wasm"
export BROWSER_PROBE_MODULE="$CARGO_TARGET_DIR/probe.wasm"
# Keep the full-store workload serial so peak allocations from unrelated
# test cases cannot change whether a case fits the worker memory budget.
cargo test --locked --offline --release -p isolator --features embedded \
    --test image_admission --test image_fitting --test packed_png --test progressive_jpeg --test page_style --test modern_rgb --test page --test page_scale --test page_pan \
    --test flow_root --test space_trim --test inline_list --test run_in --test table --test ruby --test grid --test flex --test mixed_contexts --test position --test floats \
    --test attributes --test box_sizing --test text_align --test page_patterns \
    --test structural --test hsl --test overflow_wrap --test directory \
    --test selector_lists --test font_shorthand --test logical_edges --test media_width --test variable_edges --test form_paint --test gradients \
    --test rounded_borders --test overflow_scroll --test basic_transforms --test sticky_flow --test bundled_faces \
    --test box_limits --test text_spacing --test table_spans --test flex_layout \
    --test grid_tracks --test generated_content --test box_effects --test html_defaults --test html_tree --test foreign_content --test list_inline --test margin_joining --test beside_floats --test table_widths --test page_details --test small_stack -- --test-threads=1
cargo test --locked --offline --release -p isolator --lib --features paint-checkpoint
sh tests/build-probe.sh
cargo build --offline --locked --release -p isolator --features denial-probe
cargo build --offline --locked --release -p protocol --example isolated-check
cargo tree --offline --locked -p isolator -e normal > target/interpreter-tree.txt
if grep -Eq 'wasi |wasmtime |engine |protocol |browser |resources |tls |broker ' target/interpreter-tree.txt; then
    echo 'Unexpected interpreter dependency' >&2
    exit 1
fi
cargo build --locked --offline --release -p broker --example controlled-broker
broker="$CARGO_TARGET_DIR/release/examples/controlled-broker"
worker="$CARGO_TARGET_DIR/release/isolated-renderer"
if [ "$(uname -s)" = Darwin ]; then
    app=$(mktemp -d "$CARGO_TARGET_DIR/isolator.XXXXXXXX")
    trap 'rm -rf "$app"' EXIT
    bundle="$app/IsolatedRenderer.app"
    mkdir -p "$bundle/Contents/MacOS"
    cp crates/protocol/macos/Info.plist "$bundle/Contents/Info.plist"
    plutil -replace CFBundleIdentifier -string local.browser-engine.interpreted "$bundle/Contents/Info.plist"
    plutil -replace CFBundleExecutable -string isolated-renderer "$bundle/Contents/Info.plist"
    cp "$worker" "$bundle/Contents/MacOS/"
    worker="$bundle/Contents/MacOS/isolated-renderer"
    codesign --force --sign - --entitlements crates/protocol/macos/Worker.entitlements "$bundle"
    codesign --verify --strict "$bundle"
    codesign -d --entitlements - --xml "$worker" > "$app/signed.plist"
    test "$(plutil -convert json -o - "$app/signed.plist")" = '{"com.apple.security.app-sandbox":true}'
    otool -L "$worker"
    # The synthetic broker has no real network authority. It must not share
    # the interpreter identity, even for this in-memory exchange.
    other="$app/ControlledBroker.app"
    mkdir -p "$other/Contents/MacOS"
    cp crates/protocol/macos/Info.plist "$other/Contents/Info.plist"
    plutil -replace CFBundleIdentifier -string local.browser-engine.controlled-broker "$other/Contents/Info.plist"
    plutil -replace CFBundleExecutable -string controlled-broker "$other/Contents/Info.plist"
    cp "$broker" "$other/Contents/MacOS/"
    broker="$other/Contents/MacOS/controlled-broker"
    codesign --force --sign - --entitlements crates/protocol/macos/Worker.entitlements "$other"
    codesign --verify --strict "$other"
    codesign -d --entitlements - --xml "$broker" > "$app/broker.plist"
    test "$(plutil -convert json -o - "$app/broker.plist")" = '{"com.apple.security.app-sandbox":true}'
fi
# A process with a zero file-size ceiling must report through a pipe, even
# if the enclosing build redirects stdout to a log file.
report=$("$worker" --denial-probe)
printf "%s\n" "$report"
"$CARGO_TARGET_DIR/release/examples/isolated-check" "$worker" "$broker"
