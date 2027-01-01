#!/bin/sh
# Build the page script worker against the reserved VM in a private tree.
# usage: worker.sh <new worker path> [--unconfined]
# Only the Linux check builds it unconfined. That never compiles on a Mac.
# Leaves the registry cache, ordinary lock and shared target untouched.
set -eu
umask 077
output=$1 features=reserved-vm
case "${2:-}" in "") ;; --unconfined) features=unconfined-test ;; *) exit 2 ;; esac
test ! -e "$output"
export CARGO_INCREMENTAL=0 CARGO_NET_OFFLINE=true
# Name exactly the reviewed input. An unstaged edit would build one tree
# and record another.
git diff --quiet -- Cargo.lock Cargo.toml crates tests/audit-scope || {
    echo "Stage or discard changes to the worker's inputs first." >&2
    exit 1
}
tree=$(git write-tree)
echo "Page script worker input tree $tree"
mkdir -p target
work=$(mktemp -d "$PWD/target/page-script.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
git archive "$tree" Cargo.lock Cargo.toml crates tests/audit-scope >"$work/input.tar"
(
    cd "$work"
    tar xf input.tar
    touch .reserved-vm
    python3 -B crates/script/reserve/vm.py
    set -- --locked --offline --release -p page-script --features "$features" --bin page-script
    export CARGO_TARGET_DIR="$work/target"
    cargo clippy "$@" -- -D warnings
    cargo build "$@"
)
cp "$work/target/release/page-script" "$output"
