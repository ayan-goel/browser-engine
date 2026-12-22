#!/bin/sh
set -eu
export CARGO_INCREMENTAL=0 LC_ALL=C

# Run only in fresh private exports. Pin the Cargo workspace, engine and
# fixture sources before building to prevent accidental mixed revisions.
for rev in dc63148 5783bc7; do
    (
        cd "$rev"
        case "$rev" in
            dc63148) digest=794ae53341ec757ba442b6862a394b1db5bbd7b207a641271c95eb84b7129e43 ;;
            5783bc7) digest=9459cf99a2d22d6fe899132f0a20c991d821ab2b22f305e80c80f9aa85f09dac ;;
        esac
        find . -type f | sort | xargs shasum -a 256 > "../$rev.files"
        echo "$digest  ../$rev.files" | shasum -a 256 -c -
        shasum -a 256 -s -c tests/fixtures/SHA256SUMS
        cargo build --locked --offline --release --target-dir target -p engine --lib --example offline -j 1
        cp ../style-check.rs .
        rustc -D warnings --edition 2024 -O -L dependency=target/release/deps \
            --extern engine=target/release/libengine.rlib style-check.rs
    )
done
