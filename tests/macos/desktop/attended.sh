#!/bin/sh
# Explicit attended runs only. Never add this mode to make verify.
set -eu
cd "$(dirname "$0")/../../.."
package() {
    name=$1
    bundle="target/$name.app"
    mkdir -p "$bundle/Contents/MacOS"
    info="$bundle/Contents/Info.plist"
    cp crates/platform-macos/Bundle/Info.plist "$info"
    plutil -replace CFBundleIdentifier -string "local.browser-engine.attended.$name" "$info"
    plutil -replace CFBundleName -string "$name" "$info"
    plutil -replace CFBundleExecutable -string "$name" "$info"
    cp "$2" "$bundle/Contents/MacOS/$name"
    codesign --force --sign - "$bundle"
    codesign --verify --strict "$bundle"
}
exercise() {
    name=$1
    label=$2
    shift 2
    # open reports whether Launch Services started the app. Require the
    # test program's own completion record before accepting the run.
    log="$PWD/target/$label.out"
    err="$PWD/target/$label.err"
    : > "$log"
    : > "$err"
    open -W -n --stdout "$log" --stderr "$err" "$PWD/target/$name.app" --args "$@"
    cat "$log"
    case "$label" in
        focus) grep -Fxq 'Desktop checks finished: --attended' "$log"
               grep -Fxq 'Copy and paste passed.' "$log" ;;
        actions) grep -Fxq 'B4 ReaderWindow decisions passed.' "$log"
                 grep -Fxq 'B3 ReaderWindow transfers passed.' "$log" ;;
        move) grep -Fxq 'Desktop checks finished: --move' "$log" ;;
    esac
}
case "${1:-}" in
    build)
        package ReaderFocus target/desktop/checks
        package ReaderActions target/actions-shell/checks ;;
    focus) exercise ReaderFocus focus --attended ;;
    actions) exercise ReaderActions actions --visible --attended ;;
    move) exercise ReaderFocus move --move ;;
    *) exit 2 ;;
esac
