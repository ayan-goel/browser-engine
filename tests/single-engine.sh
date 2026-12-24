#!/bin/sh
set -eu

# The bundle and the development runner must share the same renderer. Check
# the source too, since optional imports can disappear from the final binary.
if grep -REn 'Web[K]it|WKWeb[V]iew|NSHTMLTextDocumentType|\.documentType:.*\.html' crates Makefile; then
    echo 'An external document renderer is present.' >&2
    exit 1
fi
if grep -Eq 'security\.(network|files)\.' crates/platform-macos/Bundle/Browser.entitlements; then
    echo 'The offline app must have no file chooser or network entitlements.' >&2
    exit 1
fi
# Both services confirm a paused worker. Their sources may not name an owner
# that starts one unchecked. The sealed v2 diagnostic is a separate build.
if grep -nE 'Pool::(new|public)\(|[^_]page_launch\(' -r crates/platform-macos/Broker \
    crates/platform-macos/Renderer/Launcher/PageService crates/platform-macos/Pages; then
    echo 'A service would start an unconfirmed worker.' >&2
    exit 1
fi
sh tests/network-child.sh
