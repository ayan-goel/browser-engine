#!/bin/sh
set -eu
. tests/rust/env.sh
# The ordinary module must never acquire a larger ceiling through Cargo
# feature unification. Only this temporary study copy accepts larger HTML.
mkdir -p target
work=$(mktemp -d "$PWD/target/page-cost.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
cp Cargo.toml Cargo.lock "$work"
cp -R crates "$work/"
python3 - "$work/crates/protocol/src/page/request.rs" <<'PY'
from pathlib import Path
import re
import sys

path = Path(sys.argv[1])
study, changes = re.subn(r"MAX_HTML: usize = \d+ \* 1024;", "MAX_HTML: usize = 512 * 1024;", path.read_text())
if changes != 1:
    raise SystemExit("Verify the HTML ceiling before measuring")
path.write_text(study)
PY
(
    cd "$work"
    export CARGO_TARGET_DIR="$work/target"
    cargo rustc --offline --locked -p render-module --release --target wasm32-unknown-unknown -- \
        -C link-arg=--max-memory=201326592
    export BROWSER_RENDER_MODULE="$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/render_module.wasm"
    cargo build --release --offline --locked -p isolator --features cost-probe --bin isolated-renderer
    cargo build --release --offline --locked -p protocol --lib
    if test "$(uname)" = Darwin; then
        codesign --force --sign - target/release/isolated-renderer
    fi
)
rustc --edition=2024 -O benchmarks/page-reference.rs -L dependency="$work/target/release/deps" \
    --extern protocol="$work/target/release/libprotocol.rlib" -o "$work/reference"
python3 -B benchmarks/page-cost.py "$work/target/release/isolated-renderer" "$work/reference" "$@"
