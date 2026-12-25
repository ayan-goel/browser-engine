#!/bin/sh
set -eu
. tests/rust/env.sh
test "$(uname -s -m)" = "Darwin arm64"
umask 077
export MACOSX_DEPLOYMENT_TARGET=14.4 CARGO_TARGET_DIR="$(pwd -P)/target"
mkdir -p "$CARGO_TARGET_DIR"
work=$(mktemp -d "$CARGO_TARGET_DIR/binding.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
# The instrumented executable must never replace a regular Cargo artifact.
export CARGO_TARGET_DIR="$work/target"
src=tests/broker-binding
host=crates/platform-macos
broker=$host/Broker
app="$work/template/Browser.app"
service="$app/Contents/XPCServices/Broker.xpc"
mkdir -p "$app/Contents/MacOS" "$service/Contents/MacOS"
compile() {
    swiftc -swift-version 5 -warnings-as-errors -O -target arm64-apple-macosx14.4 \
        -module-cache-path "$work/swift" -D PACKAGED_RENDERER -D BROKER_CHECKS \
        "$host/Renderer/Identity.swift" "$broker/Channel.swift" "$broker/BrokerPipe.swift" "$@"
}
compile "$src/client/main.swift" -o "$app/Contents/MacOS/Browser"
compile "$broker/Service/BrokerService.swift" "$broker/Service/Lease.swift" \
    "$host/Renderer/Launcher/BoundHelper.swift" "$src/service/"*.swift -o "$service/Contents/MacOS/Broker"

for bundle in "$app" "$service"; do
    mkdir -p "$bundle/Contents/Resources"
    cp tests/fixtures/color.html "$bundle/Contents/Resources"
done
cp "$host/Bundle/Info.plist" "$app/Contents"
cp "$broker/Service/Info.plist" "$service/Contents"
for mode in normal resistant; do
    # Never change sealed code under a running service, even on a slow exit.
    app="$work/$mode/Browser.app"
    mkdir -p "$work/$mode"
    cp -R "$work/template/Browser.app" "$app"
    set --
    if test "$mode" = resistant; then
        # Enable the example's existing child stdio checks on this build.
        clang -arch arm64 -Wall -Wextra -Werror -c "$src/resistant.c" -o "$work/resistant.o"
        set -- --cfg test -C "link-arg=$work/resistant.o"
    fi
    cargo rustc --locked --offline --release -p broker --example public-broker -- "$@"
    cp "$CARGO_TARGET_DIR/release/examples/public-broker" \
        "$app/Contents/XPCServices/Broker.xpc/Contents/MacOS/Controlled"
    python3 -B "$src/seal.py" "$app" "$mode"
    sh tests/network-child.sh "$app"
    "$app/Contents/MacOS/Browser" "$mode"
done
