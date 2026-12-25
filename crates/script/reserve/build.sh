#!/bin/sh
# Build the local page worker against the reserved VM in a private tree.
# usage: build.sh <new worker path> <dev|release> [extra cargo features]
# Leaves the registry cache, ordinary lock and shared target untouched.
set -eu
. tests/rust/env.sh
umask 077
output=$1
profile=$2
features=reserved-vm${3:+,$3}
case "$profile" in dev) folder=debug ;; release) folder=release ;; *) exit 2 ;; esac
test ! -e "$output"
export CARGO_INCREMENTAL=0 CARGO_NET_OFFLINE=true
# Name exactly the reviewed input. An unstaged edit would build one tree
# and record another.
git diff --quiet -- Cargo.lock Cargo.toml crates tests/fixtures tests/audit-scope || {
    echo "Stage or discard changes to the worker's inputs first." >&2
    exit 1
}
tree=$(git write-tree)
echo "Local page worker input tree $tree"
mkdir -p target
work=$(mktemp -d "$PWD/target/local-page.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
git archive "$tree" Cargo.lock Cargo.toml crates tests/fixtures tests/audit-scope >"$work/input.tar"
(
    cd "$work"
    tar xf input.tar
    touch .reserved-vm
    python3 -B crates/script/reserve/vm.py
    set -- --locked --offline --profile "$profile" -p script --features "$features" --bin local-page
    export CARGO_TARGET_DIR="$work/target"
    cargo clippy "$@" -- -D warnings
    cargo build "$@"
)
cp "$work/target/$folder/local-page" "$output"
