#!/bin/sh
# Instrument disposable Linux archives only. Never time full layout or
# allocation requests with this extra clock and diagnostic output.
set -eu
. tests/rust/env.sh
export CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1
unset CARGO_TARGET_DIR
mkdir -p target
scratch=$(mktemp -d "$PWD/target/setup.XXXXXXXX")
echo "$scratch"
base=67d91f5a5cbffa4290fff8fe2388056454194104
candidate=${1:-HEAD}
git rev-parse "$base:crates/engine/src" "$candidate:crates/engine/src"
for side in base candidate; do
    dir=$scratch/$side
    mkdir "$dir"
    rev=$candidate
    if [ "$side" = base ]; then rev=$base; fi
    git archive "$rev" Cargo.toml Cargo.lock crates tests/fixtures | tar xf - -C "$dir"
    # Include flow construction and optional passes. Sample before final
    # placement, but defer writing until after link compaction.
    sed -i '/let mut flow = Flow::new(Block::viewport(width)/i\    let start = std::time::Instant::now();
    /let (mut flow, _) = walk/i\    let setup = start.elapsed().as_nanos();
    /links::compact_links/a\    eprintln!("{} {} {}", width, setup, start.elapsed().as_nanos());
    ' "$dir/crates/engine/src/styled/input.rs"
    (cd "$dir" && cargo build --locked --offline --release -p engine --lib)
    rustc --edition 2024 -D warnings -O -L dependency="$dir/target/release/deps" \
        --extern engine="$dir/target/release/libengine.rlib" benchmarks/line-speed.rs -o "$dir/probe"
    cat >"$dir/sample" <<'EOF'
#!/bin/sh
cd "$(dirname "$0")" || exit 1
exec ./probe "$@" 2>"$1.setup"
EOF
    chmod 700 "$dir/sample"
done
for run in a b; do
    python3 -B benchmarks/flow-setup.py "$scratch/base" "$scratch/candidate" > "$scratch/$run.txt"
    tail -n 1 "$scratch/$run.txt"
done
