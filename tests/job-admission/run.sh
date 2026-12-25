#!/bin/sh
# Build the reviewed test overlay only in a fresh tree. Leave the ordinary
# lock, registry cache, application and target artifacts untouched.
set -eu
. tests/rust/env.sh
umask 077
export CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1 CARGO_NET_OFFLINE=true
unset CARGO_TARGET_DIR
mkdir -p target
root=$(pwd -P)
work=$(mktemp -d "$root/target/queue.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
git diff --quiet
tree=$(git write-tree)
echo "Input tree $tree"
git archive "$tree" Cargo.lock Cargo.toml crates tests/fixtures >"$work/input.tar"
cd "$work"
tar xf input.tar
touch .reserved-vm
python3 -B "$root/tests/job-admission/prepare.py"
for profile in dev release; do
    nice -n 12 cargo test --offline --locked --profile "$profile" -p script -- --test-threads=1 --nocapture
    nice -n 12 cargo clippy --offline --locked --profile "$profile" -p script --all-targets -- -D warnings
done
if test "$(uname -s)" = Darwin; then
    sh crates/script/macos/check.sh
fi
