#!/bin/sh
# Stage and seal Broker.xpc for the trial app of ADR 244.
# usage: broker.sh <app> <build UUID> <mode> <child>
# child: replies | sockets | access
set -eu
test "$(uname -s -m)" = "Darwin arm64"
test "$#" = 4
app=$1 build=$2 mode=$3 child=$4
host=crates/platform-macos
src="$host/Broker"
grants="$host/Bundle/Browser.entitlements"
# INVARIANT: The one place that selects the network grant. It repeats the
# lock, so calling this script directly cannot go around the recipe.
if test "$mode" = --live-trial; then
    test "$child" = sockets
    python3 -IB "$host/LivePath/ready.py"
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
        if test "$mode" = --live-trial; then sh "$host/LivePath/activate.sh" --child
        else make network-child; fi
        cp "$CARGO_TARGET_DIR/network-child/release/network-broker" "$tool" ;;
    *) exit 2 ;;
esac
case "$mode" in
    --live-path) ;;
    --signed-live-path) set -- "$@" -D LOCAL_DEVELOPMENT ;;
    --live-trial) set -- "$@" -D LOCAL_DEVELOPMENT -D LIVE_TRIAL ;;
    *) exit 2 ;;
esac

# The service library never contains socket code. Only the child above does.
cargo build --release --locked --offline -p broker -p resources --lib
rustc --edition 2024 -O -D warnings "$src/Service/bridge.rs" --crate-type staticlib \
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
pin_child "$service"
seal "$service" "$identifier.broker" "$grants"
plutil -replace BrokerCDHash -string "$hash" "$app/Contents/Info.plist"
