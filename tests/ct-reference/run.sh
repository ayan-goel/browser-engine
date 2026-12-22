#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
test "$(uname -s)" = Linux
export LC_ALL=C
sha256sum --strict -c crates/tls/tests/chains/SHA256SUMS
sha256sum --strict -c tests/ct-reference/SHA256SUMS

# Keep the host verifier and its trace outside every browser build.
mkdir -p target
tmp=$(mktemp -d target/ct-reference.XXXXXXXX)
trap 'rm -rf "$tmp"' EXIT
trap 'exit 1' HUP INT TERM
# Some Linux images ship OpenSSL 3 headers only with Node. Use those
# declarations if needed. No Node library or executable participates.
if ! test -r /usr/include/openssl/ct.h && test -r /usr/local/include/node/openssl/ct.h; then
    export C_INCLUDE_PATH=/usr/local/include/node
fi
cc -std=c11 -Wall -Wextra -Werror -O2 tests/ct-reference/main.c \
    tests/ct-reference/embedded.c -l:libcrypto.so.3 -o "$tmp/check"
env -i PATH=/usr/bin:/bin LC_ALL=C strace -f -qq -e trace=%network \
    -o "$tmp/network" "$tmp/check"
if ! test -f "$tmp/network" || test -s "$tmp/network"; then
    echo 'Missing or nonempty network trace.' >&2
    exit 1
fi
echo 'No network calls by the reference executable.'
