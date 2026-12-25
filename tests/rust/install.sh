#!/bin/sh
# Install the pinned Rust inside this project (ADR 251).
# usage: sh tests/rust/install.sh
# It writes only to target/rust, or to BROWSER_RUST when that is set. It never
# runs rustup or sudo and changes no profile, PATH or default toolchain.
set -eu
umask 022
cd "$(dirname "$0")/../.."
pins="$PWD/tests/rust/pins.txt"
home=${BROWSER_RUST:-$PWD/target/rust}
crates=${CARGO_HOME:-$HOME/.cargo}/registry
case "$home" in /*) ;; *) echo 'BROWSER_RUST must be an absolute path.' >&2; exit 2 ;; esac
case "$(uname -s -m)" in
    'Darwin arm64') host=aarch64-apple-darwin ;;
    'Linux x86_64') host=x86_64-unknown-linux-gnu ;;
    *) echo 'No reviewed Rust for this computer.' >&2; exit 1 ;;
esac
if test -e "$home"; then
    # Replacing a compiler under a running build could mix two of them.
    echo "$home already exists. Remove it first to install again." >&2
    exit 1
fi
version=$(awk '$1 == "release" {print $2}' "$pins")
date=$(awk '$1 == "release" {print $3}' "$pins")
mkdir -p "$(dirname "$home")"
work=$(mktemp -d "$home.partial.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
trap 'exit 1' HUP INT TERM
mkdir "$work/rust" "$work/unpack"
for name in "rustc-$version-$host" "cargo-$version-$host" "clippy-$version-$host" \
    "rustfmt-$version-$host" "rust-std-$version-$host" "rust-std-$version-wasm32-unknown-unknown"; do
    archive="$work/$name.tar.xz"
    digest=$(awk -v file="$name.tar.xz" '$1 == "sha256" && $3 == file {print $2}' "$pins")
    test "${#digest}" = 64
    curl --proto '=https' --proto-redir '=https' --tlsv1.2 -fsS \
        -o "$archive" "https://static.rust-lang.org/dist/$date/$name.tar.xz"
    # INVARIANT: Nothing is unpacked before its digest matches. The pins come
    # from the manifest that Rust's release key signed.
    echo "$digest  $archive" | shasum -a 256 -c - >/dev/null
    rm -rf "$work/unpack/tree"
    mkdir "$work/unpack/tree"
    tar -xJf "$archive" -C "$work/unpack/tree"
    rm "$archive"
    # Copy each component's files and skip the bundled installer script.
    for part in "$work/unpack/tree/$name"/*/; do
        rm -f "$part/manifest.in"
        cp -R "$part." "$work/rust/"
    done
done
python3 -IB tests/rust/crates.py Cargo.lock "$crates" "$work/rust/cargo/registry"
cp "$pins" "$work/rust/pins.txt"
mv "$work/rust" "$home"
export BROWSER_RUST="$home"
. tests/rust/env.sh
rustc -vV
cargo -V
