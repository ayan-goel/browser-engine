#!/bin/sh
# NOT ENABLED. The single load of step 12 of docs/trial-day.md (ADR 244).
# usage: TRIAL_PAGE=… TRIAL_COMMIT=… TRIAL_EVIDENCE_DIR=… open.sh
#
# HARD STOP: Ayan's final go covers one page, one build and one time. A person
# types it here, into a terminal. No option, file or variable replaces that.
set -eu
src=crates/platform-macos/LivePath
app=target/live-path/trial/Browser.app
python3 -IB "$src/ready.py"
inspect() {
    codesign --verify --deep --strict "$app" || return 1
    python3 -B tests/live-path/inspect_bundle.py "$app" local.browser-engine.livepath.trial sockets --trial
}
report=$(inspect)
printf '%s\n' "$report"
if ! test -t 0 || ! test -t 1; then
    echo 'Only a person at a terminal can start the trial.' >&2
    exit 1
fi
digest=${report##* }
test "${#digest}" = 64
case "$digest" in *[!0-9a-f]*) exit 1 ;; esac
echo "Page   $TRIAL_PAGE"
echo "Commit $TRIAL_COMMIT"
echo "App CodeDirectory SHA-256    $digest"
echo 'Go on only if Ayan said yes today to this page, this app and this time.'
printf 'Type "open once" and the first 12 characters of the app digest: '
read -r typed
if test "$typed" != "open once $(printf %.12s "$digest")"; then
    echo 'Not started.' >&2
    exit 1
fi
# INVARIANT: a user can take time to answer. Do not spend the load
# if the checked build, evidence or source changed while waiting.
current=$(inspect)
if test "$current" != "$report"; then
    echo 'Trial app changed. Not started.' >&2
    exit 1
fi
python3 -IB "$src/ready.py" --opening
# ready.py refuses a folder with any other file, so this spends the one load
# before the app can start. A second run stops at the first check above.
(set -C; umask 077; date -u +%Y-%m-%dT%H:%M:%SZ >"$TRIAL_EVIDENCE_DIR/opened")
exec open -n -W "$app"
