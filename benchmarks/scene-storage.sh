#!/bin/sh
# Compare the last pre-positioning engine, integrated layout and candidate.
# Use independent archives and targets so no library or guest crosses builds.
set -eu
. tests/rust/env.sh
export CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1
unset CARGO_TARGET_DIR
old=4acc212c4144d2ee7ad69b2bb5cb21b1756c909c
base=475d31b393560cfaeee7cd3c4d73e1f0b16d700b
candidate=$(git rev-parse --verify "${1:-HEAD}^{tree}")
mkdir -p target
out=$(mktemp -d "$PWD/target/scene-storage.XXXXXXXX")
echo "$out"
build="$out/build"
mkdir "$build"
trap 'rm -rf "$build"' EXIT
case "$(uname -s)" in
    Darwin) shasum -a 256 -c tests/fixtures/SHA256SUMS ;;
    Linux) sha256sum -c tests/fixtures/SHA256SUMS ;;
    *) exit 1 ;;
esac
{
    uname -srm
    rustc -Vv
    python3 -V
    git rev-parse "$old" "$base" "$candidate"
    git rev-parse "$old:crates/engine/src" "$base:crates/engine/src" "$candidate:crates/engine/src"
} > "$out/inputs.txt"

for side in old base candidate; do
    case "$side" in
        old) revision=$old ;;
        base) revision=$base ;;
        candidate) revision=$candidate ;;
    esac
    dir="$build/$side"
    mkdir "$dir"
    git archive "$revision" Cargo.toml Cargo.lock crates tests/fixtures tests/build-renderer.sh |
        tar xf - -C "$dir"
    for file in Cargo.toml Cargo.lock crates/inflate crates/engine/Cargo.toml \
        crates/engine/src/font/fixture crates/engine/examples/offline/fixtures.rs \
        crates/engine/examples/viewport-alloc/counter.rs tests/fixtures; do
        diff -qr "$file" "$dir/$file"
    done
    lib="$dir/target/release"
    (cd "$dir" && cargo build --release --offline --locked -p engine --lib)
    rustc --edition 2024 -D warnings -O -L dependency="$lib/deps" \
        --extern engine="$lib/libengine.rlib" benchmarks/line-speed.rs \
        --cfg allocations -o "$dir/allocations"
    # The older engine lacks positioning. Only measure the common controls.
    if [ "$side" = old ]; then continue; fi
    for file in crates/isolator crates/render-module crates/protocol crates/resources tests/build-renderer.sh; do
        diff -qr "$file" "$dir/$file"
    done
    rustc --edition 2024 -D warnings -O -L dependency="$lib/deps" \
        --extern engine="$lib/libengine.rlib" benchmarks/scene-storage.rs -o "$dir/layers"
    (cd "$dir" && sh tests/build-renderer.sh &&
        cargo build --release --offline --locked -p protocol --lib &&
        BROWSER_RENDER_MODULE="$dir/target/renderer.wasm" cargo build --release --locked --offline \
            -p isolator --features cost-probe --bin isolated-renderer --target-dir "$build/host")
    rustc --edition 2024 -D warnings -O -L dependency="$lib/deps" \
        --extern protocol="$lib/libprotocol.rlib" benchmarks/page-reference.rs -o "$dir/reference"
    cp "$build/host/release/isolated-renderer" "$dir/"
    if [ "$(uname -s)" = Darwin ]; then codesign -f -s - "$dir/isolated-renderer"; fi
done
for run in a b; do
    python3 -B benchmarks/scene-storage.py "$build" > "$out/$run.txt"
done
cmp "$out/a.txt" "$out/b.txt"
echo "Complete reports in $out"
