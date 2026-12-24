#!/bin/sh
# Exercise the page worker without a sandbox on Linux. The unconfined build
# cannot compile on macOS, where native.sh checks the signed package instead.
# usage: run.sh [dev|release]
set -eu
test "$(uname -s)" = Linux
profile=${1:-dev}
umask 077
mkdir -p target
work=$(mktemp -d "$PWD/target/local-file.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
sh crates/script/reserve/build.sh "$work/unconfined" "$profile" unconfined-test
sh crates/script/reserve/build.sh "$work/ordinary" "$profile"
# INVARIANT: without a verified sandbox the shipping build refuses to start.
# It must exit before it announces readiness or reads any input.
status=0
output=$("$work/ordinary" 7 </dev/null 2>&1) || status=$?
test "$status" = 20 && test -z "$output"
export LOCAL_PAGE_WORKER="$work/unconfined" PYTHONDONTWRITEBYTECODE=1
cd tests/local-file
python3 pages.py
python3 hostile.py
