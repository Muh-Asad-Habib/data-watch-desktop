#!/bin/sh
# Registers and (re)starts the background service after install or upgrade.
/usr/bin/data-watch-daemon install || true
systemctl restart data-watch.service 2>/dev/null || true
exit 0
