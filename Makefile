HOST := crates/platform-macos
SWIFT_FLAGS := -swift-version 5 -warnings-as-errors -target arm64-apple-macosx14.0 \
	-module-cache-path "$(CURDIR)/target/swift-build-cache" -import-objc-header $(HOST)/Reader.h

.PHONY: build run check native-test release

build:
	cargo build --locked -p browser
	swiftc $(SWIFT_FLAGS) $(HOST)/*.swift target/debug/libbrowser.a -o target/debug/Reader

run: build
	./target/debug/Reader

check:
	sh tests/pages.sh
	python3 tests/documentation.py
	python3 -B tests/page-study/pressure/test_pair.py
	python3 -B tests/composition/test_pins.py
	python3 -B tests/composition/test_artifacts.py
	python3 -B tests/composition/test_linkage.py
	python3 -B tests/composition/test_load.py
	python3 -B tests/verified-launch/test_check.py
	python3 -B tests/live-path/test_ready.py
	python3 -B tests/live-path/test_inspect.py
	python3 -B tests/live-path/test_inventory.py
	python3 -B tests/test_isolation_roles.py
	python3 -B tests/owned-launch/test_receipts.py
	python3 -B tests/composition/access/test_controls.py
	python3 -B benchmarks/test_native.py
	python3 -B benchmarks/test_viewport.py
	python3 -B benchmarks/test_viewport_alloc.py
	python3 -B benchmarks/test_apple.py
	sh tests/single-engine.sh
	sh tests/page-script/run.sh
	shasum -a 256 -c tests/fixtures/SHA256SUMS
	shasum -a 256 -c tests/fixtures/SANS-SHA256SUMS
	shasum -a 256 -c tests/wpt/SHA256SUMS
	shasum -a 256 -c crates/script/fixtures/SHA256SUMS
	shasum -a 256 -c crates/tls/tests/rsa/SHA256SUMS
	shasum -a 256 -c crates/tls/tests/content/SHA256SUMS
	shasum -a 256 -c crates/tls/tests/receipts/SHA256SUMS
	shasum -a 256 -c crates/tls/tests/chains/SHA256SUMS
	shasum -a 256 -c crates/tls/tests/issuers/SHA256SUMS
	shasum -a 256 -c crates/tls/tests/status/SHA256SUMS
	cargo fmt --all -- --check
	cargo clippy --workspace --all-targets --locked -- -D warnings
	cargo test --workspace --locked
	cargo test --locked -p engine --example offline
	cargo test --locked -p engine --example viewport

native-test: build
	./target/debug/Reader --self-test

release:
	cargo build --workspace --release --locked
	swiftc $(SWIFT_FLAGS) -O $(HOST)/*.swift target/release/libbrowser.a -o target/release/Reader

BUNDLE := $(HOST)/Bundle
APP := target/Browser.app
BINARY := $(APP)/Contents/MacOS/Browser

.PHONY: browser verify launcher-test page-test pressure-test
browser: release
	mkdir -p $(APP)/Contents/MacOS $(APP)/Contents/Resources
	cp crates/engine/src/font/fixture/OFL.txt $(APP)/Contents/Resources/OFL.txt
	cp $(BUNDLE)/Info.plist $(APP)/Contents/Info.plist
	cp target/release/Reader $(BINARY)
	codesign --force --sign - --entitlements $(BUNDLE)/Browser.entitlements $(APP)
	codesign --verify --strict $(APP)
	plutil -lint $(APP)/Contents/Info.plist
	sh tests/network-child.sh $(APP) target/release/libbrowser.a
	python3 -B tests/composition/linkage.py browser $(BINARY)

verify: check native-test signed-host-test
	$(MAKE) -f tests/protocol.mk sandbox-test
	sh crates/script/macos/check.sh
	sh tests/isolated.sh
	$(MAKE) launcher-test
	sh tests/broker-study/run.sh
	$(MAKE) page-test
	$(MAKE) pressure-test
	$(MAKE) packaged-test
	sh tests/launch-pages/run.sh
	sh tests/packaged-broker/run.sh
	$(MAKE) composition-test
	./target/release/Reader --self-test
	@nm -gjU target/actions-shell/checks > target/action-symbols.txt
	@nm -gjU $(BINARY) > target/browser-symbols.txt
	@for symbol in _fixture_run _fixture_step; do \
		grep -Fxq "$$symbol" target/action-symbols.txt || exit 1; \
		if grep -Fxq "$$symbol" target/browser-symbols.txt; then exit 1; fi; \
	done
	@otool -L $(BINARY) > target/frameworks.txt
	@! grep -Eq '/(Web[K]it|WebCore|JavaScriptCore)\.framework/' target/frameworks.txt

# A separate package with the owner-approved Open File action. The ordinary
# browser target keeps no file grant.
.PHONY: local-browser local-file-test
local-browser:
	sh crates/platform-macos/LocalFile/build.sh

local-file-test:
	sh crates/platform-macos/LocalFile/build.sh --checks
	python3 -B tests/local-file/native.py

launcher-test:
	mkdir -p target
	python3 tests/launch-study/check.py > target/launcher.csv.partial
	mv target/launcher.csv.partial target/launcher.csv
	cat target/launcher.csv

page-test:
	mkdir -p target
	python3 tests/launch-study/check.py --page > target/page.csv.partial
	mv target/page.csv.partial target/page.csv
	cat target/page.csv

pressure-test:
	mkdir -p target
	python3 tests/launch-study/check.py --pressure

include tests/macos/host.mk
include tests/network-child.mk
include tests/live-path.mk

.PHONY: isolated-browser packaged-test
isolated-browser:
	sh crates/platform-macos/Renderer/package.sh

packaged-test: isolated-browser
	clang -O2 -Wall -Wextra -Werror tests/packaged/Transfer.c -o target/isolated/lifetime-check
	target/isolated/lifetime-check
	clang -fblocks -O2 -Wall -Wextra -Werror -mmacosx-version-min=14.0 tests/packaged/Owner.c -o target/isolated/owner-check
	target/isolated/owner-check
	python3 -B tests/packaged/verify.py

# Local opt-in only. Neither verify nor a normal build may select an account.
.PHONY: development-test
development-test:
	sh crates/platform-macos/Renderer/package.sh --development
	python3 -B tests/packaged/development.py

.PHONY: composition-test signed-composition-test
composition-test:
	sh tests/composition/run.sh --composition

# Only the separately authorized local check selects an existing identity.
signed-composition-test:
	sh tests/composition/run.sh --signed-composition

.PHONY: launch-binding-test
launch-binding-test:
	sh tests/launch-binding/run.sh

# Reviewable pictures for docs/design. The extra file only changes how the
# native window buttons draw, and no window is shown.
.PHONY: design-captures
design-captures:
	cargo build --locked -p browser
	swiftc $(SWIFT_FLAGS) -D ACTIVE_CAPTURE $(HOST)/*.swift tests/macos/capture/*.swift target/debug/libbrowser.a -o target/debug/Captures
	./target/debug/Captures --self-test
