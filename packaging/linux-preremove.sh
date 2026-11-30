#!/bin/sh
# Remove the service only on real uninstall (deb: "remove"/"purge", rpm: $1 = 0), not on upgrade.
case "$1" in
    remove|purge|0) /usr/bin/data-watch-daemon uninstall 2>/dev/null || true ;;
esac
exit 0
