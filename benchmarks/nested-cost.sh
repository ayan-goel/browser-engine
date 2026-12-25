#!/bin/sh
# Compile each revision in an independent directory so Cargo cannot reuse
# the other layout library or guest. Only the interpreter host is shared.
set -eu
. tests/rust/env.sh
base=0428ff9c73c883b50013d36fbd5e7b59f60639a6
candidate=${1:-HEAD}
mode=${2:-full}
case "$mode" in full|native) ;; *) exit 2 ;; esac
export CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1
unset CARGO_TARGET_DIR
mkdir -p target
out=$(mktemp -d "$PWD/target/nested.XXXXXXXX")
echo "$out"
scratch="$out/build"
mkdir "$scratch"
trap 'rm -rf "$scratch"' EXIT
case "$(uname -s)" in
    Darwin) shasum -a 256 -c tests/fixtures/SHA256SUMS ;;
    Linux) sha256sum -c tests/fixtures/SHA256SUMS ;;
    *) exit 1 ;;
esac
{
    uname -srm
    rustc -Vv
    python3 -V
    git rev-parse "$base" "$candidate"
    git rev-parse "$base:crates/engine/src" "$candidate:crates/engine/src"
} > "$out/inputs.txt"

for side in base candidate; do
    dir="$scratch/$side"
    mkdir "$dir"
    rev=$candidate
    if [ "$side" = base ]; then rev=$base; fi
    git archive "$rev" Cargo.toml Cargo.lock crates tests/fixtures tests/build-renderer.sh |
        tar xf - -C "$dir"
    # Refuse differences outside the measured engine in build inputs and
    # fixtures. Both probes use the same callback and counter source.
    for file in Cargo.toml Cargo.lock crates/inflate crates/engine/Cargo.toml \
        crates/engine/src/font/fixture crates/engine/examples/offline/fixtures.rs \
        crates/engine/examples/viewport-alloc/counter.rs tests/fixtures; do
        diff -qr "$file" "$dir/$file"
    done
    lib="$dir/target/release"
    (cd "$dir" && cargo build --release --offline --locked -p engine --lib)
    for probe in timing allocations; do
        rustc --edition 2024 -D warnings -O -L dependency="$lib/deps" \
            --extern engine="$lib/libengine.rlib" benchmarks/line-speed.rs \
            --cfg "$probe" -o "$dir/$probe"
    done
    if [ "$mode" = full ]; then
        for file in crates/isolator crates/render-module crates/protocol crates/resources tests/build-renderer.sh; do
            diff -qr "$file" "$dir/$file"
        done
        (cd "$dir" && sh tests/build-renderer.sh &&
            cargo build --release --offline --locked -p protocol --lib)
        rustc --edition 2024 -D warnings -O -L dependency="$lib/deps" \
            --extern protocol="$lib/libprotocol.rlib" benchmarks/page-reference.rs -o "$dir/reference"
        BROWSER_RENDER_MODULE="$dir/target/renderer.wasm" cargo build --release --locked --offline \
            -p isolator --features cost-probe --bin isolated-renderer --target-dir "$scratch/host"
        cp "$scratch/host/release/isolated-renderer" "$dir/"
        if [ "$(uname -s)" = Darwin ]; then codesign -f -s - "$dir/isolated-renderer"; fi
    fi
done

capture() {
    python3 -B benchmarks/nested-cost.py "$1" "$scratch/base" "$scratch/candidate"
}
for run in a b; do
    capture time > "$out/$run.txt"
    capture alloc > "$out/alloc-$run.txt"
    if [ "$mode" = full ]; then capture guest > "$out/guest-$run.txt"; fi
done
cmp "$out/alloc-a.txt" "$out/alloc-b.txt"
if [ "$mode" = full ]; then cmp "$out/guest-a.txt" "$out/guest-b.txt"; fi
echo "Complete reports in $out"
