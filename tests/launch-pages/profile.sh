# Sourced only by the ad hoc v4 runner and its explicit fixture build.
page_profile() {
    case "$1" in
        debug) profile=dev; out=debug; cc=-O0; swift=-Onone ;;
        release) profile=release; out=release; cc=-O2; swift=-O ;;
        *) exit 2 ;;
    esac
    case "$2" in
        ordinary) features=embedded; probe= ;;
        paint) features=paint-checkpoint; probe=-DPAGE_PAINT_CHECK ;;
        *) exit 2 ;;
    esac
    # Give each pair its own static identifier. Keep all pin construction
    # in the original source and reject anything except a generated UUID.
    case "$3" in *[!A-F0-9-]*|'') exit 2 ;; esac
    test "${#3}" -eq 36
    id="local.browser-engine.raster-$3"
    identity="$work/Identity.swift"
    sed "s/\"local.browser-engine.rust\"/\"$id\"/" "$src/Identity.swift" > "$identity"
    grep -qF "static let client = \"$id\"" "$identity"
}
