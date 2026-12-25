# Select the one reviewed Rust for this shell. Source it from the repository
# root before any cargo or rustc call, as ADR 251 requires.
#
# INVARIANT: No other compiler may build the browser. rustup is bypassed, so
# neither its default toolchain nor an automatic download can take part.
rust_refuse() {
    echo "$1 Run: sh tests/rust/install.sh" >&2
    exit 1
}
# Several checkouts may share one installed copy by naming it here.
BROWSER_RUST=${BROWSER_RUST:-$PWD/target/rust}
case "$BROWSER_RUST" in /*) ;; *) rust_refuse 'BROWSER_RUST must be an absolute path.' ;; esac
rust_pins=tests/rust/pins.txt
# The copied pin list also refuses an install left over from an earlier pin,
# even when both releases report the same version text.
cmp -s "$rust_pins" "$BROWSER_RUST/pins.txt" || rust_refuse 'The project Rust is missing or differs from its pins.'
# Settings that would swap the compiler behind Cargo's back.
unset RUSTUP_TOOLCHAIN RUSTC RUSTC_WRAPPER RUSTC_WORKSPACE_WRAPPER RUSTDOC \
    CARGO_BUILD_RUSTC CARGO_BUILD_RUSTC_WRAPPER CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER CARGO_BUILD_RUSTDOC
for rust_tool in rustc cargo; do
    test "$("$BROWSER_RUST/bin/$rust_tool" -V 2>/dev/null)" = "$(sed -n "s/^$rust_tool //p" "$rust_pins")" ||
        rust_refuse "The project $rust_tool is not the pinned version."
done
# Cargo looks for its subcommands in its own home first. A separate home also
# keeps the user's registry cache unchanged.
export BROWSER_RUST CARGO_HOME="$BROWSER_RUST/cargo" PATH="$BROWSER_RUST/bin:$PATH"
unset rust_pins rust_tool
unset -f rust_refuse
