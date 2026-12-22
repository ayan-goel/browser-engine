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
	cargo fmt --all -- --check
	cargo clippy --workspace --all-targets --locked -- -D warnings
	cargo test --workspace --locked

native-test: build
	./target/debug/Reader --self-test

release:
	cargo build --workspace --release --locked
	swiftc $(SWIFT_FLAGS) -O $(HOST)/*.swift target/release/libbrowser.a -o target/release/Reader

BUNDLE := $(HOST)/Bundle
CHECKS := target/BrowserChecks.app
WEB_COMMON := $(wildcard $(HOST)/Profile/*.swift $(HOST)/Web/*.swift $(HOST)/Shell/*.swift $(HOST)/App/*.swift)
READER_VIEWS := $(filter-out $(HOST)/ReaderChecks.swift,$(wildcard $(HOST)/Reader*.swift))
WEB_SOURCES := $(WEB_COMMON) $(READER_VIEWS) $(HOST)/Checks/*.swift
APP := target/Browser.app
APP_SOURCES := $(filter-out %Checks.swift %Capture.swift,$(WEB_COMMON)) $(READER_VIEWS) $(HOST)/Launcher/main.swift


.PHONY: web-check-build web-test
web-check-build:
	cargo build --locked -p browser
	mkdir -p $(CHECKS)/Contents/MacOS
	cp $(BUNDLE)/Info.plist $(CHECKS)/Contents/Info.plist
	plutil -replace CFBundleIdentifier -string local.browser-engine.tests $(CHECKS)/Contents/Info.plist
	swiftc $(SWIFT_FLAGS) -whole-module-optimization $(WEB_SOURCES) target/debug/libbrowser.a -o $(CHECKS)/Contents/MacOS/Browser
	codesign --force --sign - --entitlements $(BUNDLE)/Browser.entitlements $(CHECKS)
	codesign --verify --strict $(CHECKS)

web-test: web-check-build
	printf 'sandbox sentinel\n' > target/denied.txt
	@export RESTART_ID=$$(uuidgen) OUTSIDE_FIXTURE="$(CURDIR)/target/denied.txt"; \
		$(CHECKS)/Contents/MacOS/Browser --prepare && $(CHECKS)/Contents/MacOS/Browser
	OUTSIDE_FIXTURE="$(CURDIR)/target/denied.txt" $(CHECKS)/Contents/MacOS/Browser

.PHONY: browser
browser:
	cargo build --release --locked -p browser
	mkdir -p $(APP)/Contents/MacOS
	cp $(BUNDLE)/Info.plist $(APP)/Contents/Info.plist
	swiftc $(SWIFT_FLAGS) -O -whole-module-optimization $(APP_SOURCES) target/release/libbrowser.a -o $(APP)/Contents/MacOS/Browser
	codesign --force --sign - --entitlements $(BUNDLE)/Browser.entitlements $(APP)
	codesign --verify --strict $(APP)

.PHONY: network-smoke
network-smoke: web-check-build
	printf 'sandbox sentinel\n' > target/denied.txt
	OUTSIDE_FIXTURE="$(CURDIR)/target/denied.txt" $(CHECKS)/Contents/MacOS/Browser --network-smoke
