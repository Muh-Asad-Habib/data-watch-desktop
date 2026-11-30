#!/bin/sh
# Removes Data Watch from macOS. Run: sudo data-watch-uninstall
if [ "$(id -u)" -ne 0 ]; then echo "Please run with sudo." >&2; exit 1; fi
/usr/local/bin/data-watch-daemon uninstall 2>/dev/null || true
rm -rf "/Applications/Data Watch.app"
rm -f /usr/local/bin/data-watch /usr/local/bin/data-watch-daemon /usr/local/bin/data-watch-uninstall
pkgutil --forget io.github.muh-asad-habib.datawatch >/dev/null 2>&1 || true
echo "Data Watch removed. Usage history is kept in /Library/Application Support/DataWatch."