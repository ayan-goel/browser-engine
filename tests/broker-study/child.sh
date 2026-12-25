#!/bin/sh
set -eu
. tests/rust/env.sh
# Only the two study drivers set the endpoints. Run the built executable
# before signing so a missing file or listener can never count as denial.
: "${STUDY_ROOT:?missing control directory}" "${STUDY_PORT:?missing control port}"
export CARGO_TARGET_DIR="$PWD/target"
cargo build --release --locked --offline -p broker --example checked-broker
"$CARGO_TARGET_DIR/release/examples/checked-broker" --positive-control
