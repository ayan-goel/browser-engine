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
# The owner approved one user-selected grant for one separate package. Any
# other file with a file grant, or a second chooser, needs a new decision.
grants=$(git grep -lE 'security\.files\.' -- '*.entitlements' '*.plist' || true)
if [ "$grants" != crates/platform-macos/LocalFile/Host.entitlements ]; then
    echo "Unexpected file grants: $grants" >&2
    exit 1
fi
choosers=$(git grep -lE 'NS(Open|Save)Panel\(|fileImporter|bookmarkData|startAccessingSecurityScoped' -- '*.swift' || true)
if [ "$choosers" != crates/platform-macos/LocalFile/OpenFile.swift ]; then
    echo "Unexpected file chooser or bookmark: $choosers" >&2
    exit 1
fi
# Only the package recipe may select the menu action and its grant.
if git grep -nE 'D LOCAL_FILE|LocalFile/Host\.entitlements|src/Host\.entitlements' -- '*.sh' '*.mk' '*.py' Makefile |
    grep -vE "^(crates/platform-macos/LocalFile/build\.sh|tests/single-engine\.sh|tests/isolation_roles\.py|tests/local-file/native\.py):"; then
    echo 'Another recipe selects the local file grant.' >&2
    exit 1
fi
# The worker's denial check has a synthetic target only in one test control.
if git grep -n 'denial-root-test' -- '*.sh' '*.mk' '*.py' '*.swift' Makefile |
    grep -vE '^(tests/single-engine\.sh|tests/local-file/native\.py):'; then
    echo 'A recipe relaxes the page worker sandbox check.' >&2
    exit 1
fi
# Both services confirm a paused worker. Their sources may not name an owner
# that starts one unchecked. The sealed v2 diagnostic is a separate build.
if grep -nE 'Pool::(new|public)\(|[^_]page_launch\(' -r crates/platform-macos/Broker \
    crates/platform-macos/Renderer/Launcher/PageService crates/platform-macos/Pages; then
    echo 'A service would start an unconfirmed worker.' >&2
    exit 1
fi
# Pages reach the script engine's C code, so its known defects set a floor.
python3 -B tests/script_engine.py
sh tests/network-child.sh
sh tests/trial-evidence.sh
