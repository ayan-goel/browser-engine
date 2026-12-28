# Explicit local browser build. It signs the app without opening any site.
.PHONY: https-browser
https-browser:
	sh crates/platform-macos/LivePath/build.sh sockets --browser

# These separate test targets never hold a network permission.
.PHONY: live-path live-path-test
live-path:
	sh crates/platform-macos/LivePath/build.sh replies

live-path-test:
	python3 -B tests/live-path/native.py
