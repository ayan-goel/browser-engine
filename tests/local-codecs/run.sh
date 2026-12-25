#!/bin/sh
set -eu
. tests/rust/env.sh
umask 077
src=tests/local-codecs
export CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0
mkdir -p target
shasum -a 256 -c "$src/SHA256SUMS"
for profile in debug release; do
(
    work=$(mktemp -d "$PWD/target/codecs.XXXXXXXX")
    trap 'rm -rf "$work"' EXIT
    flag=dev opt=-O0
    if test "$profile" = release; then flag=release opt=-O2; fi
    nice -n 12 cargo test --locked --offline --profile "$flag" -p engine --lib image::tests::
    nice -n 12 cargo build --locked --offline --profile "$flag" -p engine --lib
    lib="target/$profile"
    set -- --edition=2024 -Dwarnings -L "dependency=$lib/deps" --extern "engine=$lib/libengine.rlib"
    rustc "$@" --test "$src/paint.rs" -o "$work/control"
    "$work/control"
    rustc "$@" "$src/paint.rs" -o "$work/paint"
    # The independent stripes reach the same Rust checks on Linux.
    python3 -B - "$work/paint" <<'PY'
import struct
import subprocess
import sys
colors = [bytes.fromhex(s) for s in ("ef6a44ff", "f9c84eff", "1e768aff")]
frame = struct.pack("<4sHH", b"RGBA", 120, 60) + b"".join(c * 2400 for c in colors)
subprocess.run([sys.argv[1]], input=frame, check=True, timeout=5)
PY
    if test "$(uname -s -m)" = "Darwin arm64"; then
        python3 -B "$src/bundle.py" "$work" "$opt"
        python3 -B "$src/verify.py" "$work"
    else
        echo "Native codec checks require the pinned Apple Silicon libraries."
    fi
)
done
