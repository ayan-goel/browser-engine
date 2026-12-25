#!/bin/sh
# No new dependency or system face lookup. Only this opt-in test uses
# the matching local shaping library and the pinned source font.
set -eu
. tests/rust/env.sh
export CARGO_NET_OFFLINE=true CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1
src=tests/pinned-shaper
# Link the engine Cargo just built, even when the caller keeps a separate cache.
out=${CARGO_TARGET_DIR:-$PWD/target}
mkdir -p "$out"
work=$(mktemp -d "$out/shaping.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
shasum -a 256 -c tests/fixtures/SHA256SUMS
for profile in dev release; do
    lib=$out/debug
    if test "$profile" = release; then lib=$out/release; fi
    nice -n 12 cargo build --offline --locked -p engine --lib --profile "$profile"
    set -- --edition 2024 -D warnings -L "dependency=$lib/deps" --extern "engine=$lib/libengine.rlib"
    if test "$profile" = release; then set -- "$@" -O; fi
    rustc "$@" --test "$src/select.rs" -o "$work/select"
    "$work/select"
    rustc "$@" "$src/raster.rs" -o "$work/raster"
    python3 -B "$src/check.py" "$work/raster" >"$work/$profile.txt"
    cat "$work/$profile.txt"
done
cmp "$work/dev.txt" "$work/release.txt"
