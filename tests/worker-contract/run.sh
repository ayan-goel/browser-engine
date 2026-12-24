#!/bin/sh
set -eu
test "$(uname -s -m)" = "Darwin arm64"
case "${1:-}" in
    debug) opt=-O0 ;;
    release) opt=-O2 ;;
    *) echo 'expected debug or release' >&2; exit 2 ;;
esac
umask 077
src=tests/worker-contract
work=$(mktemp -d "$(cd "${TMPDIR:-/private/tmp}" && pwd -P)/worker-contract.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
export TMPDIR="$work" MACOSX_DEPLOYMENT_TARGET=14.0
grants=crates/platform-macos/Bundle/Browser.entitlements
inherit=crates/platform-macos/Renderer/Launcher/Raster.entitlements
app="$work/Contract.app"
mac="$app/Contents/MacOS"
id=local.browser-engine.worker-contract.$(sh tests/study-id.sh worker-contract)
mkdir -p "$mac"
info="$app/Contents/Info.plist"
plutil -create xml1 "$info"
plutil -insert CFBundleIdentifier -string "$id" "$info"
plutil -insert CFBundleExecutable -string Contract "$info"
plutil -insert CFBundlePackageType -string APPL "$info"

compile() {
    clang -arch arm64 -std=gnu17 "$opt" -Wall -Wextra -Werror "$@"
}

compile "$src/test_policy.c" -o "$work/policy"
"$work/policy"
python3 -B "$src/test_check.py"

# A real team is the point of the team cases, so there is no ad hoc mode.
# A missing or ambiguous identity stops the run instead of downgrading it.
. crates/platform-macos/Pages/signing.sh
select_signer --signed-composition
for name in Worker Other Loose; do
    # Loose runs the genuine source under an ad hoc signature.
    marker=W
    if test "$name" = Other; then marker=O; fi
    if test "$name" = Loose; then marker=L; fi
    compile "-DMARKER='$marker'" "$src/worker.c" -o "$mac/$name"
done
signer=$identity
seal "$mac/Worker" "$id.worker" "$inherit"
genuine=$hash
seal "$mac/Other" "$id.worker" "$inherit"
other=$hash
identity=-
seal "$mac/Loose" "$id.worker" "$inherit"
loose=$hash
identity=$signer
test "$genuine" != "$other" && test "$genuine" != "$loose"

quote() { printf '"%s"' "$(printf '%s' "$1" | sed 's/"/\\"/g')"; }
chain='anchor apple generic and certificate leaf[subject.OU] ='
pinned="identifier \"$id.worker\" and cdhash H\"$genuine\""
{
    echo "#define TOOLS $(quote "$mac/")"
    echo "#define PINNED $(quote "$pinned")"
    echo "#define LOOSE $(quote "identifier \"$id.worker\" and cdhash H\"$loose\"")"
    echo "#define TEAM $(quote "$chain \"$team\"")"
    echo "#define FOREIGN $(quote "$chain \"AAAAAAAAAA\"")"
    echo '#define RULE PINNED " and " TEAM'
} > "$work/pins.h"
compile -include "$work/pins.h" "$src/main.c" "$src/process.c" "$src/identity.c" "$src/trials.c" \
    "$src/loss.c" "$src/measure.c" -framework Security -framework CoreFoundation -o "$mac/Contract"
seal "$app" "$id" "$grants"
codesign --verify --deep --strict "$app"
python3 -B "$src/harness.py" "$mac"
