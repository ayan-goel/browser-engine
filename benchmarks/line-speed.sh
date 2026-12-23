#!/bin/sh
# Run from the candidate checkout. Use only local revisions and cached crates.
set -eu
base=${1:-59ba4df7883bc7602ec80cc4b1caeb25e179dc68}
candidate=${2:-HEAD}
export CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1
unset CARGO_TARGET_DIR
mkdir -p target
scratch=$(mktemp -d "$PWD/target/lines.XXXXXXXX")
echo "$scratch"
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
} > "$scratch/inputs.txt"
for side in base candidate; do
    dir=$scratch/$side
    mkdir "$dir"
    rev=$candidate
    set --
    if [ "$side" = base ]; then
        rev=$base
        set -- --cfg baseline
    fi
    git archive "$rev" Cargo.toml Cargo.lock crates tests/fixtures | tar xf - -C "$dir"
    (cd "$dir" && cargo build --offline --locked --release -p engine --lib)
    rustc --edition 2024 -D warnings -O -L dependency="$dir/target/release/deps" \
        --extern engine="$dir/target/release/libengine.rlib" benchmarks/line-speed.rs \
        "$@" -o "$dir/probe"
done
# Both builds share exactly the same data and probe. Refuse font or loader
# drift before treating a changed time as a change in measurement work.
for file in Cargo.toml Cargo.lock crates/inflate crates/engine/Cargo.toml \
    crates/engine/src/font/fixture crates/engine/examples/offline/fixtures.rs tests/fixtures; do
    diff -qr "$scratch/base/$file" "$scratch/candidate/$file"
    diff -qr "$file" "$scratch/candidate/$file"
done
for run in a b; do
    python3 -B benchmarks/line-speed.py "$scratch/base/probe" "$scratch/candidate/probe" \
        > "$scratch/$run.txt"
    tail -n 1 "$scratch/$run.txt"
done
sh benchmarks/line-alloc.sh "$scratch"
