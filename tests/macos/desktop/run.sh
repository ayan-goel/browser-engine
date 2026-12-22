#!/bin/sh
# usage: run.sh <checks binary> desktop|displays
# Shows windows only when the program's own guard allows it.
set -eu
checks=$1
if [ "$2" = displays ]; then
    exec "$checks" --displays
fi
# Ask for the clipboard's types, not its contents. Replace it only when plain
# text is all it holds, since this script could not restore anything else.
types=$(osascript -e 'clipboard info' 2>/dev/null) || types=unknown
others=$(printf %s "$types" | tr ',' '\n' | grep -Ev '^ *([0-9]+|«class utf8»|«class ut16»|string|Unicode text)? *$' || true)
if [ -n "$others" ]; then
    echo "The clipboard holds more than plain text, so it stays untouched."
    exec "$checks" --desktop
fi
# Keep the text in this shell alone. Never echo it or write it to a file.
saved=$(pbpaste; printf x)
trap 'printf %s "${saved%x}" | pbcopy' EXIT
status=0
BE_CLIPBOARD=1 "$checks" --desktop || status=$?
exit "$status"
