# The Make half of env.sh. A failed check stops before the first recipe.
BROWSER_RUST := $(shell . tests/rust/env.sh && printf %s "$$BROWSER_RUST")
ifeq ($(BROWSER_RUST),)
$(error No recipe may use another Rust)
endif
export BROWSER_RUST
export CARGO_HOME := $(BROWSER_RUST)/cargo
export PATH := $(BROWSER_RUST)/bin:$(PATH)
unexport RUSTUP_TOOLCHAIN RUSTC RUSTC_WRAPPER RUSTC_WORKSPACE_WRAPPER RUSTDOC
unexport CARGO_BUILD_RUSTC CARGO_BUILD_RUSTC_WRAPPER CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER CARGO_BUILD_RUSTDOC
