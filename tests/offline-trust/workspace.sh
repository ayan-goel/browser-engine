#!/bin/sh
# Both studies compile private TLS test modules. Keep their fixture inputs
# in a fresh workspace so the product never contains the test exporter.
set -eu
umask 077
work=$1
mkdir "$work/crates" "$work/tests"
cp Cargo.toml Cargo.lock "$work/"
for manifest in crates/*/Cargo.toml; do
    dir=${manifest%/*}
    if test "$dir" != crates/tls; then
        ln -s "$PWD/$dir" "$work/$dir"
    fi
done
cp -R crates/tls "$work/crates/"

# Keep the original path for both the exporter and a private candidate.
# The caller verifies the source manifest. Verify the staged copy too.
root=tests/ct-reference/amazon-root-ca-3.der
mkdir "$work/tests/ct-reference"
cp "$root" "$work/$root"
cmp "$root" "$work/$root"
roots="$work/crates/tls/src/certificate/roots"
cp tests/offline-trust/fixture.rs "$roots/"
printf '\n#[path = "fixture.rs"]\nmod fixture;\n' >> "$roots/paths.rs"
