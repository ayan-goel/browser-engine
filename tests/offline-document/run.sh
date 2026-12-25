#!/bin/sh
# Archive both studies together so a passing result names the precise inputs.
set -eu
. tests/rust/env.sh
test "$#" -eq 0
umask 077
export CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1 CARGO_NET_OFFLINE=true
git diff --quiet
tree=$(git write-tree)
echo "Offline document input tree $tree"
mkdir -p target
work=$(mktemp -d "$PWD/target/offline-document.XXXXXXXX")
signed=
cleanup() {
    rm -rf "$work"
    if test -n "$signed"; then rm -rf "$signed"; fi
}
trap cleanup EXIT
git archive "$tree" Cargo.lock Cargo.toml crates tests/fixtures tests/audit-scope \
    tests/job-admission tests/offline-document >"$work/source.tar"
cd "$work"
tar xf source.tar
export CARGO_TARGET_DIR="$work/target"
shasum -a 256 -c crates/script/fixtures/SHA256SUMS
touch .reserved-vm
python3 -B tests/job-admission/prepare.py
study=tests/offline-document
python3 -B "$study/install.py"
nice -n 12 cargo fmt -p script -- --check
case "$(uname -s)" in
    Linux) profiles="dev release" ;;
    Darwin)
        test "$(uname -m)" = arm64
        profiles=release
        signed=$(mktemp -d /private/tmp/be-script-check.XXXXXXXX)
        ;;
    *) exit 1 ;;
esac
python3 -B "$study/peers.py"
for profile in $profiles; do
    set -- --locked --offline --profile "$profile" -p script \
        --bin script-worker --example document-reference
    if test -n "$signed"; then
        set -- "$@" --features sandbox-test --example script-check
    fi
    nice -n 12 cargo build "$@"
    nice -n 12 cargo clippy "$@" -- -D warnings
    bin="$CARGO_TARGET_DIR/$profile"
    if test "$profile" = dev; then bin="$CARGO_TARGET_DIR/debug"; fi
    worker="$bin/script-worker"
    if test -n "$signed"; then
        sh crates/script/macos/bundle.sh "$worker" "$signed/ScriptWorker.app"
        worker="$signed/ScriptWorker.app/Contents/MacOS/script-worker"
        otool -L "$worker" > "$signed/frameworks.txt"
        if grep -Eq '/(Web[K]it|WebCore|JavaScriptCore)\.framework/' "$signed/frameworks.txt"; then
            exit 1
        fi
        # Require the existing positive and sandbox denial controls and
        # compiled worker suite on this very binary before document input.
        "$bin/examples/script-check" "$worker" "$signed"
    fi
    python3 -B "$study/check.py" "$worker" "$bin/examples/document-reference"
done
