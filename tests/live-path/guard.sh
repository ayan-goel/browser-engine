#!/bin/sh
set -eu

# ADR 244 adds a trial app beside the ordinary browser. This guard keeps the
# two apart and keeps the network recipe from being reached by accident.
# It reads sources only.
cd "$(dirname "$0")/../.."
src=crates/platform-macos/LivePath
fail() { echo "$1" >&2; exit 1; }

# The ordinary recipes never select the trial app or its flags.
if git grep -nE 'LIVE_(PATH|TRIAL|SOCKETS)|LivePath|live-path|live-trial|https-browser|browser_system|browser_seed|BROWSER_SECURITY_DATA|BROWSER_PUBLISHER_ROOTS' -- Makefile '*.mk' '*.sh' '*.py' |
    grep -vE "^($src/[a-z]+\.(sh|py)|tests/live-path/[a-z_/]+\.(sh|py)|tests/(network-child|trial-evidence)\.sh|tests/live-path\.mk):" |
    grep -vE '^crates/platform-macos/(Pages/signing|Renderer/build-pages)\.sh:' |
    grep -vE '^Makefile:[0-9]+:(include tests/live-path\.mk|	python3 -B tests/live-path/test_[a-z]+\.py)$'; then
    fail 'Another recipe selects the trial app.'
fi
# The signed worker is the only build with an OS trust adapter. Old
# issuer downloads cannot become an alternate path after a refusal.
recipes=$(git grep -lE 'browser_system|SystemTrust\.c' -- '*.sh' '*.mk' '*.py' Makefile |
    grep -v '^tests/live-path/guard.sh$')
[ "$recipes" = "$src/broker.sh" ] || fail "Unexpected system trust recipe: $recipes"
if git grep -nE 'browser_seed|BROWSER_SECURITY_DATA|BROWSER_PUBLISHER_ROOTS' -- '*.sh' '*.mk' '*.py' Makefile |
    grep -v '^tests/live-path/guard.sh:'; then
    fail 'A build still selects the legacy updater.'
fi
# INVARIANT: The network grant has one reader.
readers=$(git grep -lF 'Broker.network.entitlements' -- '*.sh' '*.mk' '*.py' '*.swift' Makefile |
    grep -vE '^tests/(network-child|live-path/guard)\.sh$')
[ "$readers" = "$src/broker.sh" ] || fail "Unexpected readers of the network grant: $readers"
grant="$src/Broker.network.entitlements"
[ "$(grep -c '<key>' "$grant")" = 2 ] || fail 'The trial grant holds more than two keys.'
grep -qF 'com.apple.security.network.client' "$grant" || fail 'The trial grant is not the client grant.'
# Every script that could build, sign or start the trial asks the lock first,
# before any other command of that path.
for script in activate open; do
    first=$(grep -vE '^(#|set |src=|app=|$)' "$src/$script.sh" | head -1)
    [ "$first" = 'python3 -IB "$src/ready.py"' ] || fail "$script.sh does not start with the lock."
done
for script in build broker; do
    grep -qE '^ +python3 -IB "\$(src|host/LivePath)/ready\.py"$' "$src/$script.sh" ||
        fail "$script.sh can prepare a trial without the lock."
done
# Only the authorized operator starts these on the day. Keep them out of automated recipes.
if git grep -nE '(activate|open)\.sh|LIVE_TRIAL_BUILD=' -- Makefile '*.mk' '*.sh' '*.py' |
    grep -vE "^($src/[a-z]+\.(sh|py)|tests/live-path/(guard\.sh|test_[a-z]+\.py)|tests/trial-evidence\.sh):"; then
    fail 'Something could start the trial recipe.'
fi
