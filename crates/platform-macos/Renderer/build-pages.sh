#!/bin/sh
# Stage a probe-free launcher and Raster for inside-out signing by the
# enclosing offline build. Never overwrite a previously signed service.
set -eu
test "$#" -le 2
test "$(uname -s -m)" = "Darwin arm64"
export MACOSX_DEPLOYMENT_TARGET=14.0 CARGO_TARGET_DIR="$PWD/target"
src=crates/platform-macos/Renderer
launcher="$src/Launcher"
service=${1:?Expected a new Launcher.xpc path}
mkdir "$service"
mkdir -p "$service/Contents/MacOS" "$CARGO_TARGET_DIR"
work=$(mktemp -d "$CARGO_TARGET_DIR/page-launcher.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
cp "$launcher/Info.plist" "$service/Contents"
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$CARGO_TARGET_DIR/renderer.wasm"
cargo build --release --offline --locked -p isolator --features embedded --bin isolated-renderer
cp "$CARGO_TARGET_DIR/release/isolated-renderer" "$service/Contents/MacOS/Raster"
clang -O2 -Wall -Wextra -Werror -fblocks -c "$launcher/PageChild.c" -o "$work/child.o"
target=14.0
header="$launcher/PageChild.h"
case "${2:-}" in
    --bound-raster)
        target=14.4
        header="$launcher/PageIO.h"
        set -- -D BOUND_RASTER "$launcher/BoundHelper.swift" "$launcher/BoundRaster.swift"
        ;;
    ""|--composition) set -- ;;
    --signed-composition) set -- -D LOCAL_DEVELOPMENT -D PAGE_COMPOSITION ;;
    *) exit 2 ;;
esac
# Never link the pathname owner into the bound service.
if [ "$target" = 14.0 ]; then
    clang -O2 -Wall -Wextra -Werror -fblocks -c "$launcher/PageSpawn.c" -o "$work/spawn.o"
    set -- "$@" "$work/spawn.o"
fi
swiftc "$@" -swift-version 5 -warnings-as-errors -target "arm64-apple-macosx$target" -O \
    -D PACKAGED_RENDERER -module-cache-path "$(pwd -P)/target/swift-cache" \
    -import-objc-header "$header" "$work/child.o" \
    "$src/Identity.swift" "$src/MessagePipe.swift" "$src/PageChannel.swift" \
    "$launcher/PageService/main.swift" -o "$service/Contents/MacOS/Launcher"
