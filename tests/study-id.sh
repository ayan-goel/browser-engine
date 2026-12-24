#!/bin/sh
# Print the fixed UUID for one signed study variant. macOS keeps a sandbox
# container per bundle identifier, so a random name would leave another
# folder in the owner's Library on every run. Code hash pins still tell
# builds apart: a stale service under a reused name is refused.
set -eu
test "$#" = 1
case "$1" in "" | *[!a-z0-9.-]*) exit 2 ;; esac
hash=$(printf 'browser-engine study %s' "$1" | shasum -a 256 | cut -c1-32 | tr a-f A-F)
test "${#hash}" = 32
printf '%s\n' "$hash" | sed -E 's/^(.{8})(.{4})(.{4})(.{4})(.{12})$/\1-\2-\3-\4-\5/'
