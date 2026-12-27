#!/bin/sh
# Build only from the named staged inputs, with the same reviewed VM
# reservation and fixes as the picked-file worker. Never patch the checkout.
set -eu
umask 077
test "$#" -eq 0
export CARGO_INCREMENTAL=0 CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1
git diff --quiet -- Cargo.toml Cargo.lock crates tests/fixtures tests/audit-scope tests/inline-script
tree=$(git write-tree)
echo "Inline worker input tree $tree"
mkdir -p target
work=$(mktemp -d "$PWD/target/inline-page.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
git archive "$tree" Cargo.toml Cargo.lock crates tests/fixtures tests/audit-scope tests/inline-script > "$work/input.tar"
cd "$work"
tar xf input.tar
python3 -B tests/inline-script/test_channel.py
python3 -BO tests/inline-script/test_channel.py
python3 -B tests/inline-script/test_identity.py
python3 -BO tests/inline-script/test_identity.py
python3 -B tests/inline-script/test_parent.py
python3 -BO tests/inline-script/test_parent.py
touch .reserved-vm
python3 -B crates/script/reserve/vm.py
export CARGO_TARGET_DIR="$work/target"
set -- --locked --offline --release -p script --features reserved-vm --bin inline-page
cargo clippy "$@" -- -D warnings
cargo build "$@"
python3 -B tests/inline-script/inline_payload.py "$work/target/release/inline-page"
if test "$(uname -s)" = Linux; then
    # The actual worker must refuse Linux before announcing readiness.
    # Only compiled unit cases below exercise the VM without a Mac launch.
    python3 -B tests/inline-script/streams.py "$work/target/release/inline-page"
elif test "$(uname -s -m)" = "Darwin arm64"; then
    # Reuse the fixed study identity to avoid creating new containers.
    # Sign only this private build, with App Sandbox as its sole grant.
    app="$work/InlineStudy.app"
    mkdir -p "$app/Contents/MacOS"
    cp crates/script/macos/Info.plist "$app/Contents/"
    cp "$work/target/release/inline-page" "$app/Contents/MacOS/script-worker"
    codesign --force --timestamp=none --sign - --options runtime \
        --entitlements crates/script/macos/Worker.entitlements "$app"
    python3 -B tests/inline-script/native.py "$app"
else
    exit 1
fi
# The process test uses this exact executable. On the Mac the signature
# and permissions must pass before the Rust driver can send any input.
cargo test "$@" -- --test-threads=1
# Keep the baseline process cases independent of the additional parent
# constraint. Derive the exact test executable from this same build.
cargo test "$@" --no-run --message-format=json >test-build.jsonl
python3 -B tests/inline-script/parent.py
