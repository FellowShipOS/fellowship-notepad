#!/bin/sh
# Install Fellowship Notepad from the release tarball. Run as your user for a per-user
# install under ~/.local, or with sudo for a system-wide install under /usr/local.
# Set PREFIX to install somewhere else (PREFIX=/opt/fellowship-notepad sh install.sh).
set -eu
cd "$(dirname "$0")"
if [ -n "${PREFIX:-}" ]; then
  bin="$PREFIX/bin"; share="$PREFIX/share"
elif [ "$(id -u)" -eq 0 ]; then
  bin=/usr/local/bin; share=/usr/local/share
else
  bin="$HOME/.local/bin"; share="$HOME/.local/share"
fi
install -Dm755 fellowship-notepad "$bin/fellowship-notepad"
install -Dm644 org.fellowship.Notepad.desktop "$share/applications/org.fellowship.Notepad.desktop"
install -Dm644 org.fellowship.Notepad.png "$share/icons/hicolor/512x512/apps/org.fellowship.Notepad.png"
command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$share/applications" || true
command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -q "$share/icons/hicolor" 2>/dev/null || true
echo "Installed fellowship-notepad to $bin/fellowship-notepad"
case ":$PATH:" in *":$bin:"*) ;; *) echo "Note: $bin is not on your PATH." ;; esac
