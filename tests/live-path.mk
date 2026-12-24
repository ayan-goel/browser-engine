# The trial app of ADR 244, always without a network permission. Nothing else
# depends on these targets. The recipe for the day is not one of them.
.PHONY: live-path live-path-test
live-path:
	sh crates/platform-macos/LivePath/build.sh replies

live-path-test:
	python3 -B tests/live-path/native.py
