HOST_CHECKS := target/HostChecks.app
HOST_BINARY := $(HOST_CHECKS)/Contents/MacOS/Browser
SERVICE := $(HOST_CHECKS)/Contents/XPCServices/Renderer.xpc
SERVICE_BINARY := $(SERVICE)/Contents/MacOS/Renderer
ACCESS_CONTROL := target/access-control

.PHONY: signed-host-test
signed-host-test: browser
	mkdir -p $(HOST_CHECKS)/Contents/MacOS $(SERVICE)/Contents/MacOS
	cp $(BUNDLE)/Info.plist $(HOST_CHECKS)/Contents/Info.plist
	plutil -replace CFBundleIdentifier -string local.browser-engine.hostchecks $(HOST_CHECKS)/Contents/Info.plist
	cp tests/macos/xpc/Info.plist $(SERVICE)/Contents/Info.plist
	sh tests/build-renderer.sh
	BROWSER_RENDER_MODULE="$(CURDIR)/target/renderer.wasm" cargo build --release --offline --locked -p isolator --features host-probe --lib
	swiftc -swift-version 5 -warnings-as-errors -target arm64-apple-macosx14.0 -O \
		-import-objc-header tests/macos/xpc/Service.h tests/macos/RenderService.swift \
		tests/macos/AccessChecks.swift tests/macos/xpc/main.swift target/release/libisolator.a -o $(SERVICE_BINARY)
	codesign --force --sign - --entitlements crates/protocol/macos/Worker.entitlements $(SERVICE)
	codesign --verify --strict $(SERVICE)
	swiftc $(SWIFT_FLAGS) -D HOST_PROBE -O $(HOST)/*.swift tests/macos/*.swift target/release/libbrowser.a -o $(HOST_BINARY)
	codesign --force --sign - --entitlements $(BUNDLE)/Browser.entitlements $(HOST_CHECKS)
	codesign --verify --strict $(HOST_CHECKS)
	@for binary in $(BINARY) $(HOST_BINARY) $(SERVICE); do \
		codesign -d --entitlements - --xml "$$binary" > target/host-entitlements.plist || exit 1; \
		test "$$(plutil -convert json -o - target/host-entitlements.plist)" = '{"com.apple.security.app-sandbox":true}' || exit 1; \
	done
	swiftc -swift-version 5 -warnings-as-errors -target arm64-apple-macosx14.0 -O \
		tests/macos/AccessChecks.swift tests/macos/control/main.swift -o $(ACCESS_CONTROL)
	sh tests/macos/recovery/build.sh
	python3 -B tests/macos/verify-host.py

ACTIONS := tests/macos/actions
ACTION_OUT := target/fixture-actions

# Build the adapter outside Cargo's browser target so neither product
# binary nor the signed host links synthetic gesture controls.
.PHONY: fixture-actions-test
verify: fixture-actions-test
fixture-actions-test:
	mkdir -p $(ACTION_OUT)
	cargo build --offline --locked -p browser
	rustc --edition=2024 -D warnings --crate-type=staticlib --extern browser=target/debug/libbrowser.rlib \
		-L dependency=target/debug/deps $(ACTIONS)/bridge.rs -o $(ACTION_OUT)/libfixture.a
	swiftc -swift-version 5 -warnings-as-errors -target arm64-apple-macosx14.0 \
		-module-cache-path "$(CURDIR)/$(ACTION_OUT)/swift-cache" -import-objc-header $(ACTIONS)/Fixture.h \
		$(ACTIONS)/*.swift $(ACTION_OUT)/libfixture.a -o $(ACTION_OUT)/checks
	$(ACTION_OUT)/checks

# Use a separate archive so parallel native builds cannot pick up probe symbols.
.PHONY: navigation-test
verify: navigation-test
navigation-test:
	cargo build --offline --locked -p browser --features navigation-probe --target-dir target/navigation
	swiftc $(SWIFT_FLAGS) -D NAVIGATION_PROBE -Xcc -DNAVIGATION_PROBE \
		$(HOST)/*.swift tests/macos/navigation/*.swift target/navigation/debug/libbrowser.a \
		-o target/navigation/Reader
	cd target/navigation && mkdir -p target && ./Reader --self-test

# Compile the actual reader controls without its launch code, profile setup
# or self-test suites. Use one Rust archive for the reader and actions.
ACTION_SHELL := target/actions-shell
ACTION_VIEWS := $(filter-out $(HOST)/main.swift %Checks.swift,$(wildcard $(HOST)/*.swift))
.PHONY: actions-shell-build actions-shell-test actions-desktop-test
verify: actions-shell-test
actions-shell-build:
	mkdir -p $(ACTION_SHELL)
	cargo build --offline --locked -p browser
	rustc --edition=2024 -D warnings --crate-type=staticlib --extern browser=target/debug/libbrowser.rlib \
		-L dependency=target/debug/deps $(ACTIONS)/bridge.rs -o $(ACTION_SHELL)/libfixture.a
	swiftc -swift-version 5 -warnings-as-errors -target arm64-apple-macosx14.0 -D ACTION_SHELL \
		-module-cache-path "$(CURDIR)/$(ACTION_SHELL)/swift-cache" -import-objc-header $(ACTIONS)/shell/Shell.h \
		$(ACTION_VIEWS) $(ACTIONS)/DecisionView.swift $(ACTIONS)/Workflow.swift $(ACTIONS)/Assertions.swift \
		tests/macos/desktop/DesktopGuard.swift $(ACTIONS)/shell/*.swift $(ACTION_SHELL)/libfixture.a -o $(ACTION_SHELL)/checks
actions-shell-test: actions-shell-build
	$(ACTION_SHELL)/checks

# Drive a signed script worker beside the native reader. Optimize both, since
# delays in an unoptimized painter say nothing about the shipped shell. Neither the bridge
# nor the worker is linked into or bundled with Browser.app.
SCRIPT_SHELL := target/script-shell
.PHONY: script-shell-test
verify: script-shell-test
script-shell-test:
	rm -rf $(SCRIPT_SHELL)/ScriptWorker.app
	mkdir -p $(SCRIPT_SHELL)
	cargo build --offline --locked --release -p script --bin script-worker --target-dir target/script-test
	sh crates/script/macos/bundle.sh target/script-test/release/script-worker $(SCRIPT_SHELL)/ScriptWorker.app
	cargo build --offline --locked --release -p browser
	rustc --edition=2024 -O -D warnings --crate-type=staticlib --extern browser=target/release/libbrowser.rlib \
		-L dependency=target/release/deps tests/macos/script/bridge.rs -o $(SCRIPT_SHELL)/libscript.a
	swiftc -O -swift-version 5 -warnings-as-errors -target arm64-apple-macosx14.0 \
		-module-cache-path "$(CURDIR)/$(SCRIPT_SHELL)/swift-cache" -import-objc-header tests/macos/script/Script.h \
		$(ACTION_VIEWS) tests/macos/script/*.swift $(SCRIPT_SHELL)/libscript.a -o $(SCRIPT_SHELL)/checks
	$(SCRIPT_SHELL)/checks "$(CURDIR)/$(SCRIPT_SHELL)/ScriptWorker.app/Contents/MacOS/script-worker"

# Show the same cases on an idle, unlocked Mac.
actions-desktop-test: actions-shell-build
	$(ACTION_SHELL)/checks --visible

# Load the shared probe into the exact app that ships, instead of building a
# second host with another identity. Neither the app nor its bundle changes.
.PHONY: app-access-test
verify: app-access-test
app-access-test: browser
	mkdir -p target/access
	clang -c -O2 -Wall -Wextra -Werror -mmacosx-version-min=14.0 tests/macos/access/Load.c -o target/access/load.o
	swiftc -swift-version 5 -warnings-as-errors -target arm64-apple-macosx14.0 -O -emit-library -module-name Injected \
		-module-cache-path "$(CURDIR)/target/swift-build-cache" \
		tests/macos/AccessChecks.swift tests/macos/access/Injected.swift target/access/load.o -o target/access/injected.dylib
	swiftc -swift-version 5 -warnings-as-errors -target arm64-apple-macosx14.0 -O \
		tests/macos/AccessChecks.swift tests/macos/control/main.swift -o target/access-control
	python3 -B tests/macos/access/verify.py

# Rehearse offscreen with every verify run. desktop-test shows real windows
# on an idle, unlocked Mac. display-test needs a second display and a person.
DESKTOP := target/desktop
.PHONY: desktop-build desktop-rehearse desktop-test display-test
verify: desktop-rehearse
desktop-build:
	mkdir -p $(DESKTOP)
	cargo build --offline --locked --release -p browser
	swiftc $(SWIFT_FLAGS) -O $(filter-out $(HOST)/main.swift,$(wildcard $(HOST)/*.swift)) \
		tests/macos/desktop/*.swift target/release/libbrowser.a -o $(DESKTOP)/checks
desktop-rehearse: desktop-build
	$(DESKTOP)/checks --rehearse
desktop-test: desktop-build
	sh tests/macos/desktop/run.sh $(DESKTOP)/checks desktop
	$(MAKE) actions-desktop-test
display-test: desktop-build
	sh tests/macos/desktop/run.sh $(DESKTOP)/checks displays

# Prebuild without activation. The operator starts each visible check
# separately once the owner confirms the desktop is available.
.PHONY: attended-build
attended-build: desktop-build actions-shell-build
	sh tests/macos/desktop/attended.sh build
