#!/bin/sh
# Stage the launcher and Raster for inside-out signing by the
# enclosing offline build. Never overwrite a previously signed service.
set -eu
test "$(uname -s -m)" = "Darwin arm64"
export MACOSX_DEPLOYMENT_TARGET=14.0 CARGO_TARGET_DIR="$PWD/target"
src=crates/platform-macos/Renderer
launcher="$src/Launcher"
service=${1:?Expected a new Launcher.xpc path}
mkdir "$service"
mkdir -p "$service/Contents/MacOS" "$CARGO_TARGET_DIR"
work=$(mktemp -d "$CARGO_TARGET_DIR/page-launcher.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
profile=release
out=release
cc=-O2
swift=-O
features=embedded
probe=
identity="$src/Identity.swift"
if [ "${2:-}" = --fixture ]; then
    test "$#" -eq 6
    case "$6" in ""|--bound-raster) ;; *) exit 2 ;; esac
    . tests/launch-pages/profile.sh
    page_profile "$3" "$4" "$5"
    set -- "$service" "$6"
fi
scripts=
if [ "${3:-}" = --scripts ]; then
    # Only the trial app's recipe packages a script worker beside Raster.
    case "$2" in --live-path|--signed-live-path|--https-browser) ;; *) exit 2 ;; esac
    test "$#" = 3
    scripts=yes
    set -- "$1" "$2"
fi
test "$#" -le 2
cp "$launcher/Info.plist" "$service/Contents"
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$CARGO_TARGET_DIR/renderer.wasm"
cargo build --profile "$profile" --offline --locked -p isolator --features "$features" --bin isolated-renderer
cp "$CARGO_TARGET_DIR/$out/isolated-renderer" "$service/Contents/MacOS/Raster"
clang "$cc" -Wall -Wextra -Werror -fblocks $probe -c "$launcher/PageChild.c" -o "$work/child.o"
target=14.0
mode=${2:-}
header="$launcher/PageChild.h"
case "${2:-}" in
    --bound-raster)
        target=14.4
        header="$launcher/PageIO.h"
        set -- -D BOUND_RASTER "$launcher/BoundHelper.swift" "$launcher/BoundRaster.swift"
        ;;
    ""|--composition) set -- ;;
    --signed-composition) set -- -D LOCAL_DEVELOPMENT -D PAGE_COMPOSITION ;;
    --live-path) set -- -D LIVE_PATH ;;
    --signed-live-path) set -- -D LIVE_PATH -D LOCAL_DEVELOPMENT ;;
    --https-browser) set -- -D LIVE_PATH -D LOCAL_DEVELOPMENT -D HTTPS_BROWSER ;;
    --live-trial) set -- -D LIVE_PATH -D LOCAL_DEVELOPMENT -D LIVE_TRIAL ;;
    *) exit 2 ;;
esac
test -z "$scripts" || set -- "$@" -D PAGE_SCRIPTS
# Only the composition's own test copy counts launches. See run.sh there.
counted=
if [ "${COMPOSITION_COUNTS:-}" = 1 ]; then
    case "${mode:?}" in --composition|--signed-composition) ;; *) exit 2 ;; esac
    counted=-DLAUNCH_COUNTS
    set -- "$@" -D LAUNCH_COUNTS -Xcc -DLAUNCH_COUNTS
fi
# Link exactly one process owner. The ordinary one confirms a paused child.
if [ "$target" = 14.0 ]; then
    clang "$cc" -Wall -Wextra -Werror -fblocks $counted -c "$launcher/PageHeld.c" -o "$work/held.o"
    set -- "$@" "$work/held.o"
fi
swiftc "$@" -swift-version 5 -warnings-as-errors -target "arm64-apple-macosx$target" "$swift" \
    -D PACKAGED_RENDERER -module-cache-path "$(pwd -P)/target/swift-cache" \
    -import-objc-header "$header" "$work/child.o" \
    "$identity" "$src/MessagePipe.swift" "$src/PageChannel.swift" \
    "$launcher/PageService/main.swift" -o "$service/Contents/MacOS/Launcher"
