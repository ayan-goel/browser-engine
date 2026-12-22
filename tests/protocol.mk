# Deliberately independent of the reader bundle and its release rules.
.PHONY: sandbox-test
sandbox-test:
	sh tests/protocol-sandbox.sh
