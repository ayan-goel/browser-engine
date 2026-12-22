HOST_CHECKS := target/HostChecks.app
HOST_BINARY := $(HOST_CHECKS)/Contents/MacOS/Browser

.PHONY: signed-host-test
signed-host-test: browser
	mkdir -p $(HOST_CHECKS)/Contents/MacOS
	cp $(BUNDLE)/Info.plist $(HOST_CHECKS)/Contents/Info.plist
	plutil -replace CFBundleIdentifier -string local.browser-engine.hostchecks $(HOST_CHECKS)/Contents/Info.plist
	swiftc $(SWIFT_FLAGS) -D HOST_PROBE -O $(HOST)/*.swift tests/macos/HostChecks.swift target/release/libbrowser.a -o $(HOST_BINARY)
	codesign --force --sign - --entitlements $(BUNDLE)/Browser.entitlements $(HOST_CHECKS)
	codesign --verify --strict $(HOST_CHECKS)
	@for binary in $(BINARY) $(HOST_BINARY); do \
		codesign -d --entitlements - --xml "$$binary" > target/host-entitlements.plist || exit 1; \
		test "$$(plutil -convert json -o - target/host-entitlements.plist)" = '{"com.apple.security.app-sandbox":true}' || exit 1; \
	done
	python3 tests/macos/verify-host.py
