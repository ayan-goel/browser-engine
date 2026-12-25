#!/bin/sh
set -eu
. tests/rust/env.sh
test "$(uname -s -m)" = "Darwin arm64"
export MACOSX_DEPLOYMENT_TARGET=14.0 CARGO_TARGET_DIR="$PWD/target"
study=tests/launch-study
mode_arg=${1:-}
page_build=false
case "$mode_arg" in --page|--pressure) page_build=true ;; esac
build=$(uuidgen)
export BROWSER_LAUNCH_BUILD="$build"
sh tests/build-renderer.sh
sh tests/build-probe.sh
export BROWSER_PROBE_MODULE="$PWD/target/probe.wasm"
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
cargo test --offline --locked --release -p isolator --lib --features paint-checkpoint -- --nocapture >&2
cargo build --offline --locked --release -p isolator --features denial-probe,paint-checkpoint \
    --message-format=json > target/launch-build.json
# Resolve the exact libc artifact from this build even with a populated cache.
libc=$(python3 - <<'PY'
import json
with open("target/launch-build.json") as lines:
    artifacts = [json.loads(line) for line in lines]
[path] = [f for entry in artifacts if entry.get("target", {}).get("name") == "libc"
          for f in entry.get("filenames", []) if f.endswith(".rlib")]
print(path)
PY
)
work=$(mktemp -d "$PWD/target/launch-study.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
app="$work/Study.app"
service="$app/Contents/XPCServices/Launcher.xpc"
tool="$service/Contents/MacOS/Raster"
mkdir -p "$app/Contents/MacOS" "$service/Contents/MacOS"
mkdir -p "$app/Contents/Resources" "$service/Contents/Resources"
cargo run --locked --offline --release -p protocol --example launch-page -- \
    "$service/Contents/Resources" "$app/Contents/Resources"
# Seal matching packets in both bundles. Only the launcher needs the
# independent output lengths and only the client needs the reply oracle.
for sequence in 1 2 3; do
    cp "$service/Contents/Resources/page-$sequence.request" "$app/Contents/Resources/"
done
identifier=local.browser-engine.launch-study
sandbox=crates/protocol/macos/Worker.entitlements
cp crates/protocol/macos/Info.plist "$app/Contents/Info.plist"
cp tests/macos/xpc/Info.plist "$service/Contents/Info.plist"
plutil -replace CFBundleIdentifier -string "$identifier" "$app/Contents/Info.plist"
plutil -replace CFBundleName -string Study "$app/Contents/Info.plist"
plutil -replace CFBundleExecutable -string Study "$app/Contents/Info.plist"
plutil -replace CFBundleIdentifier -string "$identifier.launcher" "$service/Contents/Info.plist"
plutil -replace CFBundleExecutable -string Launcher "$service/Contents/Info.plist"
cp "$sandbox" "$work/tool.plist"
/usr/libexec/PlistBuddy -c 'Add :com.apple.security.inherit bool true' "$work/tool.plist"

compile_worker() {
    rustc --edition 2024 -O -D warnings "$study/worker.rs" -L dependency=target/release/deps \
        --extern libc="$libc" --extern isolator=target/release/libisolator.rlib -o "$tool"
}
compile_worker
clang -O2 -Wall -Wextra -Werror -c "crates/platform-macos/Renderer/Launcher/Child.c" -o "$work/Child.o"
clang -O2 -Wall -Wextra -Werror "$study/pipe-check/Progress.c" -o "$work/progress-check"
"$work/progress-check" >&2
compile_study() {
    swiftc -swift-version 5 -warnings-as-errors -O "$study/Study.swift" "crates/platform-macos/Renderer/Identity.swift" \
        "crates/platform-macos/Renderer/MessagePipe.swift" tests/macos/FixtureFrame.swift "$@"
}
swiftc -swift-version 5 -warnings-as-errors -O "crates/platform-macos/Renderer/MessagePipe.swift" \
    tests/broker-study/BrokerStudy.swift "$study/pipe-check/main.swift" -o "$work/pipe-check"
"$work/pipe-check" >&2
set --
if "$page_build"; then
    swiftc -swift-version 5 -warnings-as-errors -O tests/page-study/PageBudget.swift \
        tests/page-study/resource-check/main.swift -o "$work/resource-check"
    "$work/resource-check" >&2
    set -- -D PAGE_STUDY tests/page-study/PageMeter.swift tests/page-study/TabRaster.swift
    if test "$mode_arg" = --pressure; then set -- "$@" -D PAGE_PRESSURE; fi
fi
compile_study "$@" -import-objc-header "crates/platform-macos/Renderer/Launcher/Child.h" "$study/launcher/main.swift" \
    "$study/launcher/Marker.swift" tests/macos/AccessChecks.swift "$work/Child.o" -o "$service/Contents/MacOS/Launcher"
if "$page_build"; then
    sh tests/page-study/build.sh
    set --
    for src in crates/platform-macos/*.swift; do
        case "$src" in */main.swift|*Checks.swift) continue ;; esac
        set -- "$@" "$src"
    done
    if test "$mode_arg" = --pressure; then
        set -- "$@" -D PAGE_PRESSURE tests/page-study/pressure/Pressure.swift
    fi
    # The signed client supplies its own application entry and test harness.
    compile_study -D PAGE_STUDY -import-objc-header tests/page-study/Page.h "$@" \
        "$study/client/"*.swift \
        tests/broker-study/BrokerStudy.swift tests/page-study/*.swift \
        target/page-study/libpage.a -o "$app/Contents/MacOS/Study"
else
    compile_study "$study/client/"*.swift -o "$app/Contents/MacOS/Study"
fi

# The independent services have no grants. Only a nested tool may
# inherit, and only from its own sandboxed service.
sign_study() {
    codesign --force --sign - --options runtime -i "$2" --entitlements "$3" "$1"
    codesign --verify --strict "$1"
    codesign -d --entitlements - --xml "$1" > "$work/actual.plist"
    python3 - "$work/actual.plist" "$3" "$work/tool.plist" <<'PY'
import plistlib
import sys
expected = {"com.apple.security.app-sandbox": True}
if sys.argv[2] == sys.argv[3]:
    expected["com.apple.security.inherit"] = True
with open(sys.argv[1], "rb") as stream:
    actual = plistlib.load(stream)
if actual != expected or any(value is not True for value in actual.values()):
    raise SystemExit("Unexpected signed entitlements")
PY
}
sign_study "$tool" "$identifier.launcher.raster" "$work/tool.plist"
code_hash() {
    codesign -dvvv "$1" 2> "$work/signature.txt"
    sed -n 's/^CDHash=//p' "$work/signature.txt"
}
if "$page_build"; then
    . tests/page-study/embed.sh
    embed_broker
fi
# Sign each immutable fixture inside out. The negative controls change
# one expectation at a time without changing any identifier or entitlement.
template=$app
raster_hash=$(code_hash "$tool")
wrong=0000000000000000000000000000000000000000
set -- normal client launcher raster
if test "$mode_arg" = --pressure; then set -- "$@" peer; fi
for mode do
    app="$work/$mode/Study.app"
    service="$app/Contents/XPCServices/Launcher.xpc"
    mkdir "$work/$mode"
    cp -R "$template" "$app"
    if test "$mode" = peer; then
        # Keep the same sandbox identities. Distinct sealed build UUIDs
        # give each launcher exclusive ownership of its own empty marker.
        build=$(uuidgen)
        export BROWSER_LAUNCH_BUILD="$build"
        tool="$service/Contents/MacOS/Raster"
        compile_worker
        sign_study "$tool" "$identifier.launcher.raster" "$work/tool.plist"
        raster_hash=$(code_hash "$tool")
        broker="$app/Contents/XPCServices/Broker.xpc"
        plutil -replace ClientBuild -string "$build" "$broker/Contents/Info.plist"
        sign_study "$broker" local.browser-engine.broker-study.service "$sandbox"
        plutil -replace BrokerCDHash -string "$(code_hash "$broker")" "$app/Contents/Info.plist"
    fi
    client_build=$build
    if test "$mode" = client; then client_build=$(uuidgen); fi
    plutil -replace StudyBuild -string "$client_build" "$app/Contents/Info.plist"
    plutil -replace ClientBuild -string "$build" "$service/Contents/Info.plist"
    plutil -replace AccessRoot -string "$STUDY_ROOT" "$service/Contents/Info.plist"
    plutil -replace AccessPort -string "$STUDY_PORT" "$service/Contents/Info.plist"
    expected=$raster_hash
    if test "$mode" = raster; then expected=$wrong; fi
    plutil -replace NestedCDHash -string "$expected" "$service/Contents/Info.plist"
    if test "$mode_arg" = --page && test "$mode" = normal; then
        # Recovery must fit the cold deadline even when launchd throttles the
        # interrupted identity. Seal a separate one-operation service up front.
        spare="$app/Contents/XPCServices/Replacement.xpc"
        cp -R "$service" "$spare"
        plutil -replace CFBundleIdentifier -string "$identifier.launcher.replacement" "$spare/Contents/Info.plist"
        sign_study "$spare" "$identifier.launcher.replacement" "$sandbox"
        plutil -replace ReplacementCDHash -string "$(code_hash "$spare")" "$app/Contents/Info.plist"
    fi
    sign_study "$service" "$identifier.launcher" "$sandbox"
    expected=$(code_hash "$service")
    # An interruption is ambiguous. Require the client mismatch to face
    # the exact signed launcher that served the successful series.
    if test "$mode" = normal; then launcher_hash=$expected; fi
    if test "$mode" = client; then test "$expected" = "$launcher_hash"; fi
    if test "$mode" = launcher; then expected=$wrong; fi
    plutil -replace NestedCDHash -string "$expected" "$app/Contents/Info.plist"
    sign_study "$app" "$identifier" "$sandbox"
    codesign --verify --deep --strict "$app"
    if test "$mode" = peer; then
        python3 tests/page-study/pressure/pair.py "$work/normal/Study.app/Contents/MacOS/Study" \
            "$app/Contents/MacOS/Study"
    elif test "$mode" = normal; then
        if test "$mode_arg" = --pressure; then continue; fi
        "$app/Contents/MacOS/Study"
    else
        "$app/Contents/MacOS/Study" "$mode"
    fi
done
