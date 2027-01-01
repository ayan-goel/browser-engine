#!/bin/sh
# Package the browser with the page session, both services and one broker
# child. Only the explicit local HTTPS build and the historical trial
# can give Broker.xpc a network grant. No build launches the app.
# usage: build.sh replies|sockets|access [--checks] [--signed] | sockets --browser
#        build.sh replies --checks --scripts [--signed]
# Neither `make browser` nor `make local-browser` runs or needs this.
set -eu
test "$(uname -s -m)" = "Darwin arm64"
export MACOSX_DEPLOYMENT_TARGET=14.0 CARGO_TARGET_DIR="$(pwd -P)/target"
host=crates/platform-macos
src="$host/LivePath"
child=${1:?Expected replies, sockets or access}
shift
case "$child" in replies|sockets|access) ;; *) exit 2 ;; esac
mode=--live-path checks= name=$child scripts=
# Only activate.sh sets this, and ready.py still has to agree.
trial=${LIVE_TRIAL_BUILD:-}
for option; do
    case "$option" in
        --browser)
            # Never mix test entry points, compiled replies or trial flags
            # with a browser that can actually connect.
            test "$#:$child:$trial:${SINGLE_PAGE_CHECKS:-}:${COMPOSITION_COUNTS:-}" = 1:sockets:::
            umask 077
            mode=--https-browser name=https scripts=yes
            ;;
        --checks) checks=yes name="$name-checks" ;;
        --scripts)
            # The script worker with compiled replies, for its own check.
            test "$child:$trial:${SINGLE_PAGE_CHECKS:-}" = replies::
            scripts=yes name="$name-scripts" ;;
        --signed) mode=--signed-live-path name="$name-signed" ;;
        *) exit 2 ;;
    esac
done
flags="-D LIVE_PATH"
inspect=
if test "$mode" = --https-browser; then
    flags="$flags -D HTTPS_BROWSER"
    inspect=--browser
fi
test -z "$scripts" || flags="$flags -D PAGE_SCRIPTS"
# The one-use control runs only with compiled replies and no grant.
if test -n "${SINGLE_PAGE_CHECKS:-}"; then
    test "$child:$checks:$trial" = replies:yes:
    name="single${name#replies}"
    flags="$flags -D SINGLE_PAGE_CHECKS"
fi
if test -n "$trial"; then
    test "$child$checks$mode" = sockets--live-path
    python3 -IB "$src/ready.py"
    test -z "$scripts"
    mode=--live-trial name=trial inspect=--trial
    flags="$flags -D LIVE_TRIAL"
fi
test "$mode" = --live-path || flags="$flags -D LOCAL_DEVELOPMENT"
out="target/live-path/$name"
mkdir -p "$out"
work=$(mktemp -d "$out/build.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
app="$work/Browser.app"
launcher="$app/Contents/XPCServices/Launcher.xpc"
mkdir -p "$app/Contents/MacOS" "$app/Contents/XPCServices" "$app/Contents/Resources"
. "$host/Pages/signing.sh"
select_signer "$mode"
build=$(uuidgen)
cp "$host/Bundle/Info.plist" "$app/Contents"
cp crates/engine/src/font/fixture/OFL.txt "$app/Contents/Resources/"
set_key() { plutil -replace "$2" -string "$3" "$1/Contents/Info.plist"; }
set_key "$app" CFBundleIdentifier "$identifier"
set_key "$app" StudyBuild "$build"

sh "$host/Renderer/build-pages.sh" "$launcher" "$mode" ${scripts:+--scripts}
set_key "$launcher" CFBundleIdentifier "$identifier.launcher"
set_key "$launcher" ClientBuild "$build"
seal "$launcher/Contents/MacOS/Raster" "$identifier.launcher.raster" "$host/Renderer/Launcher/Raster.entitlements"
pin_child "$launcher"
if test -n "$scripts"; then
    # A second tool with its own name, hash and nothing but the sandbox.
    sh crates/page-script/worker.sh "$launcher/Contents/MacOS/Script"
    seal "$launcher/Contents/MacOS/Script" "$identifier.launcher.script" "$host/Renderer/Launcher/Raster.entitlements"
    set_key "$launcher" ScriptCDHash "$hash"
    test -n "$inspect" || inspect=--scripts
fi
seal "$launcher" "$identifier.launcher" "$host/Bundle/Browser.entitlements"
set_key "$app" NestedCDHash "$hash"
sh "$src/broker.sh" "$app" "$build" "$mode" "$child"

sh "$src/rust.sh" "$work/liblive.a"
sources= main="$host/main.swift"
for file in "$host"/*.swift; do
    test "$file" = "$host/main.swift" || sources="$sources $file"
done
if test -n "$checks"; then
    main="tests/live-path/native/*.swift"
    flags="$flags -D LIVE_PATH_CHECKS"
fi
# Repository paths have no spaces. Splitting these lists is intended.
# shellcheck disable=SC2086
swiftc -swift-version 5 -warnings-as-errors -target arm64-apple-macosx14.0 -O $flags \
    -module-cache-path "$CARGO_TARGET_DIR/live-swift" -import-objc-header "$src/LivePath.h" \
    $sources $main "$src"/*.swift "$host/Pages/"*.swift "$host/Broker/"*.swift \
    "$host/Renderer/Identity.swift" "$host/Renderer/MessagePipe.swift" \
    "$host/Renderer/PageChannel.swift" "$host/Renderer/PageLease.swift" \
    "$host/Renderer/PageCall.swift" "$host/Renderer/PageClient.swift" \
    "$work/liblive.a" -o "$app/Contents/MacOS/Browser"
seal "$app" "$identifier" "$host/Bundle/Browser.entitlements"
codesign --verify --deep --strict "$app"
python3 -B tests/live-path/inspect_bundle.py "$app" "$identifier" "$child" $inspect

if test -e "$out/Browser.app"; then mv "$out/Browser.app" "$work/previous.app"; fi
mv "$app" "$out/Browser.app"
echo "Packaged $out/Browser.app"
