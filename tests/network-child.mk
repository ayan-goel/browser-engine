# The only recipe that compiles outbound sockets. It uses its own target
# directory so a flagged library can never replace one a study links.
# Nothing depends on this target, and it signs, packages and runs nothing.
NETWORK_CHILD := target/network-child

.PHONY: network-child
network-child:
	RUSTFLAGS='--cfg network_child' cargo build --locked --offline --release \
		--target-dir $(NETWORK_CHILD) -p broker --bin network-broker --features network-child
	@if sh tests/network-child.sh $(NETWORK_CHILD)/release/network-broker 2>/dev/null; then \
		echo 'The build guard no longer recognizes the network child.' >&2; exit 1; fi

# Linux only. The child has no resolver there, so it can reach nothing.
.PHONY: network-child-check
network-child-check: network-child
	cargo run --locked --offline --release -p broker --example child-check -- \
		$(CURDIR)/$(NETWORK_CHILD)/release/network-broker
