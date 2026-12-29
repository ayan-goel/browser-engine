#!/bin/sh
# Stage and seal the only service that may own outbound sockets.
# usage: broker.sh <app> <build UUID> <mode> <child>
# child: replies | sockets | access
set -eu
test "$(uname -s -m)" = "Darwin arm64"
test "$#" = 4
app=$1 build=$2 mode=$3 child=$4
host=crates/platform-macos
src="$host/Broker"
grants="$host/Bundle/Browser.entitlements"
# INVARIANT: Only a signed network build may select this grant. Test
# children and the page renderer always retain their offline sandbox.
if test "$mode" = --live-trial; then
    test "$child" = sockets
    python3 -IB "$host/LivePath/ready.py"
    grants="$host/LivePath/Broker.network.entitlements"
elif test "$mode" = --https-browser; then
    test "$child:${LIVE_TRIAL_BUILD:-}:${SINGLE_PAGE_CHECKS:-}" = sockets::
    umask 077
    grants="$host/LivePath/Broker.network.entitlements"
fi
service="$app/Contents/XPCServices/Broker.xpc"
export MACOSX_DEPLOYMENT_TARGET=14.0 CARGO_TARGET_DIR="$(pwd -P)/target"
out="$CARGO_TARGET_DIR/release"
. "$host/Pages/signing.sh"
select_signer "$mode"
work=$(mktemp -d "$CARGO_TARGET_DIR/live-broker.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
mkdir -p "$service/Contents/MacOS"

tool="$service/Contents/MacOS/Controlled"
set -- -D LIVE_PATH
case "$child" in
    replies)
        if test -n "${SINGLE_PAGE_CHECKS:-}"; then set -- "$@" -D SINGLE_PAGE_CHECKS; fi
        cargo build --release --locked --offline -p broker --example trial-replies
        cp "$out/examples/trial-replies" "$tool" ;;
    access)
        # The same place, parent and grants, with a probe that must be denied
        # every file and socket operation before it answers anything.
        : "${STUDY_ROOT:?}" "${STUDY_PORT:?}"
        cargo build --release --locked --offline -p broker --example checked-public
        cp "$out/examples/checked-public" "$tool"
        "$tool" --positive-control ;;
    sockets)
        # The real child. Without a network grant on its parent it has none.
        tool="$service/Contents/MacOS/Network"
        set -- "$@" -D LIVE_SOCKETS
        build_dir="$CARGO_TARGET_DIR/network-child"
        if test "$mode" = --https-browser; then
            # Isolate the private inputs and all objects that embed them.
            # The temporary tree disappears after sealing the worker.
            build_dir="$work/build"
            python3 -IB maintenance/trial/seed.py "$work/seed" "$work/roots"
            cargo run --quiet --release --locked --offline -p tls --example verify-seed < "$work/seed"
            BROWSER_SECURITY_DATA="$work/seed" BROWSER_PUBLISHER_ROOTS="$work/roots" \
                RUSTFLAGS='--cfg network_child --cfg browser_seed' \
                cargo build --locked --offline --release --target-dir "$build_dir" \
                -p broker --bin network-broker --features network-child
        elif test "$mode" = --live-trial; then
            sh "$host/LivePath/activate.sh" --child
        else
            make network-child
        fi
        cp "$build_dir/release/network-broker" "$tool" ;;
    *) exit 2 ;;
esac
case "$mode" in
    --live-path) ;;
    --https-browser) set -- "$@" -D LOCAL_DEVELOPMENT -D HTTPS_BROWSER ;;
    --signed-live-path) set -- "$@" -D LOCAL_DEVELOPMENT ;;
    --live-trial) set -- "$@" -D LOCAL_DEVELOPMENT -D LIVE_TRIAL ;;
    *) exit 2 ;;
esac

# The service library never contains socket code. Only the child above does.
cargo build --release --locked --offline -p broker -p resources --lib
# Seal the same bootstrap into the service and the child. Neither gets a
# runtime switch for a different trust source.
service_flags=
if test "$mode" = --https-browser; then
    service_flags=--cfg=browser_seed
    export BROWSER_SECURITY_DATA="$work/seed"
fi
rustc --edition 2024 -O -D warnings $service_flags "$src/Service/bridge.rs" --crate-type staticlib \
    -L "dependency=$out/deps" --extern "broker=$out/libbroker.rlib" \
    --extern "resources=$out/libresources.rlib" -o "$work/libservice.a"
swiftc -swift-version 5 -warnings-as-errors -target arm64-apple-macosx14.0 -O \
    -module-cache-path "$CARGO_TARGET_DIR/live-swift" "$@" \
    -import-objc-header "$src/Service/Bridge.h" "$host/Renderer/Identity.swift" \
    "$src/Channel.swift" "$src/BrokerPipe.swift" "$src/Service/"*.swift \
    "$work/libservice.a" -o "$service/Contents/MacOS/Broker"

cp "$src/Service/Info.plist" "$service/Contents"
plutil -replace CFBundleIdentifier -string "$identifier.broker" "$service/Contents/Info.plist"
plutil -replace ClientBuild -string "$build" "$service/Contents/Info.plist"
# Seal from the inside out. Each parent pins the exact code it may start.
seal "$tool" "$identifier.broker.child" "$host/Renderer/Launcher/Raster.entitlements"
if test "$mode" = --https-browser; then
    # Check the signed output before publishing it. An old cached worker
    # must never silently replace one with a newer issuer snapshot.
    python3 -IB - "$tool" "$service/Contents/MacOS/Broker" "$work/seed" "$work/roots" <<'PYTHON'
from pathlib import Path
import sys
program, service, seed, roots = (Path(name).read_bytes() for name in sys.argv[1:])
if not seed or not roots or any(image.count(seed) != 1 for image in (program, service)):
    raise SystemExit("Broker startup data mismatch")
if program.count(roots) != 1 or roots in service:
    raise SystemExit("Publisher roots not isolated to the worker")
PYTHON
fi
pin_child "$service"
seal "$service" "$identifier.broker" "$grants"
plutil -replace BrokerCDHash -string "$hash" "$app/Contents/Info.plist"
