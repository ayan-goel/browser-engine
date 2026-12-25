#!/bin/sh
# Compile the same probe against two local Git trees. Keep all build outputs private.
set -eu
. tests/rust/env.sh
export CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1
unset CARGO_TARGET_DIR
base=$(git rev-parse --verify "${1:-070da2c2696759a63039d80340e6c7fc68c4c42c}^{tree}")
candidate=$(git rev-parse --verify "${2:-HEAD}^{tree}")
mode=${3:-full}
case "$mode" in native|full) ;; *) exit 2 ;; esac
mkdir -p target
out=$(mktemp -d "$PWD/target/short-layout.XXXXXXXX")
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
    git rev-parse "$base" "$candidate"
    git rev-parse "$base:crates/engine/src" "$candidate:crates/engine/src"
} > "$out/inputs.txt"

for side in base candidate; do
    dir="$build/$side"
    mkdir "$dir"
    revision=$candidate
    if [ "$side" = base ]; then revision=$base; fi
    git archive "$revision" Cargo.toml Cargo.lock crates tests/fixtures tests/build-renderer.sh |
        tar xf - -C "$dir"
    # Every input apart from the engine under test must agree with the
    # checkout supplying both probes, including optional guest inputs.
    for file in Cargo.toml Cargo.lock crates/inflate crates/engine/Cargo.toml \
        crates/engine/src/font/fixture crates/engine/examples/offline/fixtures.rs \
        crates/engine/examples/viewport-alloc/counter.rs tests/fixtures; do
        diff -qr "$file" "$dir/$file"
    done
    lib="$dir/target/release"
    (cd "$dir" && cargo build --release --offline --locked -p engine --lib)
    for probe in timing allocations replay; do
        rustc --edition 2024 -D warnings -O -L dependency="$lib/deps" \
            --extern engine="$lib/libengine.rlib" benchmarks/line-speed.rs \
            --cfg "$probe" -o "$dir/$probe"
    done
    if [ "$mode" = native ]; then continue; fi
    for file in crates/isolator crates/render-module crates/protocol crates/resources tests/build-renderer.sh; do
        diff -qr "$file" "$dir/$file"
    done
    (cd "$dir" && sh tests/build-renderer.sh &&
        cargo build --release --offline --locked -p protocol --lib)
    rustc --edition 2024 -D warnings -O -L dependency="$lib/deps" \
        --extern protocol="$lib/libprotocol.rlib" benchmarks/page-reference.rs -o "$dir/reference"
    BROWSER_RENDER_MODULE="$dir/target/renderer.wasm" cargo build --release --locked --offline \
        -p isolator --features cost-probe --bin isolated-renderer --target-dir "$build/host"
    cp "$build/host/release/isolated-renderer" "$dir/"
    if [ "$(uname -s)" = Darwin ]; then codesign -f -s - "$dir/isolated-renderer"; fi
done

for run in a b; do
    for study in layout replay alloc guest; do
        if [ "$mode" = native ] && [ "$study" = guest ]; then continue; fi
        python3 -B benchmarks/short-layout.py "$study" "$build/base" "$build/candidate" \
            > "$out/$study-$run.txt"
    done
done
cmp "$out/alloc-a.txt" "$out/alloc-b.txt"
if [ "$mode" = full ]; then cmp "$out/guest-a.txt" "$out/guest-b.txt"; fi
echo "Complete reports in $out"
