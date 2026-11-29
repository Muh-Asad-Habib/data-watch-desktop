#!/bin/sh
# Data Watch Desktop installer for Linux and macOS. Run: sudo ./install.sh [--uninstall]
set -e
PREFIX=/usr/local/bin
cd "$(dirname "$0")"

if [ "$(id -u)" -ne 0 ]; then
    echo "Please run with sudo." >&2
    exit 1
fi

if [ "$1" = "--uninstall" ]; then
    "$PREFIX/data-watch-daemon" uninstall 2>/dev/null || true
    rm -f "$PREFIX/data-watch-daemon" "$PREFIX/data-watch"
    rm -f /usr/share/applications/data-watch.desktop /usr/share/pixmaps/data-watch.png
    echo "Data Watch removed. Usage history is kept in /var/lib/data-watch (macOS: /Library/Application Support/DataWatch)."
    exit 0
fi

install -m 755 data-watch-daemon "$PREFIX/data-watch-daemon"
install -m 755 data-watch "$PREFIX/data-watch"
if [ "$(uname)" = "Linux" ]; then
    install -Dm 644 icon.png /usr/share/pixmaps/data-watch.png
    install -Dm 644 data-watch.desktop /usr/share/applications/data-watch.desktop
else
    xattr -dr com.apple.quarantine "$PREFIX/data-watch" "$PREFIX/data-watch-daemon" 2>/dev/null || true
fi
"$PREFIX/data-watch-daemon" install
echo "Done. Start the app with: data-watch"
