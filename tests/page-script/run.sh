#!/bin/sh
# Check the page script worker over its pipes. Linux only, because a Mac
# worker never compiles without its sandbox check.
set -eu
test "$(uname -s)" = Linux || { echo "A Mac checks the packaged worker instead."; exit 0; }
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
sh crates/page-script/worker.sh "$work/worker" --unconfined
python3 -B tests/page-script/worker.py "$work/worker"
