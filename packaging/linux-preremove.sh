#!/bin/sh
# Remove the service on uninstall only, not on upgrade.
# deb passes "upgrade", rpm passes the remaining package count (>0 on upgrade),
# Arch only calls this on real removal.
case "$1" in upgrade|failed-upgrade|deconfigure) exit 0 ;; esac
case "$1" in ''|*[!0-9]*) ;; *) [ "$1" -gt 0 ] && exit 0 ;; esac
/usr/bin/data-watch-daemon uninstall 2>/dev/null || true
exit 0