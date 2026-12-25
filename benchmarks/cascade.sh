#!/bin/sh
# Use the same native probe for both local trees. No registry or remote lookups.
set -eu
. tests/rust/env.sh
test "$#" = 2 || { echo 'usage: sh benchmarks/cascade.sh BASE CANDIDATE' >&2; exit 2; }
export CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1 GIT_NO_LAZY_FETCH=1
unset CARGO_TARGET_DIR
base=$(git rev-parse --verify --end-of-options "$1^{tree}")
candidate=$(git rev-parse --verify --end-of-options "$2^{tree}")
case "$(uname -s)" in
    Darwin) shasum -a 256 -c tests/fixtures/SHA256SUMS ;;
    Linux) sha256sum -c tests/fixtures/SHA256SUMS ;;
    *) exit 1 ;;
esac
mkdir -p target
out=$(mktemp -d "$PWD/target/cascade.XXXXXXXX")
echo "$out"
build="$out/build"
mkdir "$build"
trap 'rm -rf "$build"' EXIT
export CASCADE_HTML="$build/theme.html" CASCADE_CSS="$build/theme.css"
python3 -B benchmarks/cascade.py generate
{
    uname -srm
    rustc -Vv
    python3 -V
    git rev-parse "$base" "$candidate"
    git rev-parse "$base:crates/engine/src" "$candidate:crates/engine/src"
    git hash-object "$CASCADE_HTML" "$CASCADE_CSS" benchmarks/cascade.rs benchmarks/cascade.py \
        benchmarks/cascade.sh benchmarks/paint-work.py benchmarks/page_document.py
} > "$out/inputs.txt"

for side in base candidate; do
    dir="$build/$side"
    mkdir "$dir"
    revision=$candidate
    if [ "$side" = base ]; then revision=$base; fi
    git archive "$revision" Cargo.toml Cargo.lock crates tests/fixtures > "$build/input.tar"
    tar xf "$build/input.tar" -C "$dir"
    for file in Cargo.toml Cargo.lock crates/inflate crates/engine/Cargo.toml \
        crates/engine/src/font/fixture crates/engine/examples/offline/fixtures.rs \
        crates/engine/examples/viewport-alloc/counter.rs tests/fixtures; do
        diff -qr "$file" "$dir/$file"
    done
    (cd "$dir" && cargo build --release --offline --locked -p engine --lib)
    lib="$dir/target/release"
    for probe in timing allocations; do
        rustc --edition 2024 -D warnings -O -L dependency="$lib/deps" \
            --extern engine="$lib/libengine.rlib" benchmarks/cascade.rs \
            --cfg "$probe" -o "$dir/$probe"
    done
done

for run in a b; do
    for study in timing allocations; do
        python3 -B benchmarks/cascade.py "$study" "$build/base" "$build/candidate" \
            > "$out/$study-$run.txt"
    done
done
cmp "$out/allocations-a.txt" "$out/allocations-b.txt"
echo "Complete reports in $out"
