#!/bin/sh
# Only the guarded Swift process may access the general pasteboard.
set -eu
case "$2" in
    displays) exec "$1" --displays ;;
    desktop) exec "$1" --desktop ;;
    *) exit 2 ;;
esac
