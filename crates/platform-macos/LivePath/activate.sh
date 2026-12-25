#!/bin/sh
# NOT ENABLED. The recipe for step 10 of docs/trial-day.md (ADR 244).
# usage: TRIAL_PAGE=… TRIAL_COMMIT=… TRIAL_EVIDENCE_DIR=… activate.sh [--child]
#
# It would give one program, the broker service, permission to connect out.
# ready.py refuses first while the evidence bundle is empty, which it is.
# This never starts the app. Only open.sh does, after Ayan's final go.
set -eu
src=crates/platform-macos/LivePath
python3 -IB "$src/ready.py"
. tests/rust/env.sh
case "$#:${1:-}" in
    0:)
        LIVE_TRIAL_BUILD=1 sh "$src/build.sh" sockets
        ;;
    1:--child)
        # broker.sh asks for this part. Both switches are named here only,
        # and the child without them never opens the bundle at all.
        RUSTFLAGS='--cfg network_child --cfg trial_evidence' cargo build --locked --offline --release \
            --target-dir target/network-child -p broker --bin network-broker \
            --features network-child,trial-evidence
        ;;
    *) exit 2 ;;
esac
