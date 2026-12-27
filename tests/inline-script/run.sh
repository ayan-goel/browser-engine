#!/bin/sh
# Build only from the named staged inputs, with the same reviewed VM
# reservation and fixes as the picked-file worker. Never patch the checkout.
set -eu
umask 077
test "$#" -eq 0
export CARGO_INCREMENTAL=0 CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1
git diff --quiet -- Cargo.toml Cargo.lock crates tests/fixtures tests/audit-scope
tree=$(git write-tree)
echo "Inline worker input tree $tree"
mkdir -p target
work=$(mktemp -d "$PWD/target/inline-page.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
git archive "$tree" Cargo.toml Cargo.lock crates tests/fixtures tests/audit-scope > "$work/input.tar"
cd "$work"
tar xf input.tar
touch .reserved-vm
python3 -B crates/script/reserve/vm.py
export CARGO_TARGET_DIR="$work/target"
set -- --locked --offline --release -p script --features reserved-vm --bin inline-page
cargo clippy "$@" -- -D warnings
cargo build "$@"
cargo test "$@" -- --test-threads=1
if test "$(uname -s)" = Linux; then
    # The actual worker must refuse Linux before announcing readiness.
    # Only compiled unit cases above exercise the VM without a Mac launch.
    status=0
    "$work/target/release/inline-page" 7 1 320 200 1 0 18 </dev/null >reply 2>errors || status=$?
    test "$status" = 20 && test ! -s reply && test ! -s errors || exit 1
    echo 'Unverified worker refused before readiness'
fi
