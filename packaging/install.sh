#!/bin/sh
# Builds mod-helper from this checkout and installs it for the current user on Linux:
# the binary, a menu entry and the icon. PREFIX=/usr/local sudo -E ./packaging/install.sh installs system-wide.
set -eu

cd "$(dirname "$0")/.."
PREFIX="${PREFIX:-$HOME/.local}"

command -v cargo >/dev/null || { echo "cargo not found: install Rust from https://rustup.rs" >&2; exit 1; }
cargo build --release --locked

install -Dm755 target/release/mod-helper "$PREFIX/bin/mod-helper"
install -Dm644 packaging/mod-helper.svg "$PREFIX/share/icons/hicolor/scalable/apps/mod-helper.svg"
mkdir -p "$PREFIX/share/applications"
cat > "$PREFIX/share/applications/mod-helper.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Mod Helper
Comment=Map and content editor for Hearts of Iron IV mods
Exec="$PREFIX/bin/mod-helper" %f
Icon=mod-helper
Categories=Development;
Terminal=false
EOF

# refresh menus and icons where the tools exist; harmless if they don't
command -v update-desktop-database >/dev/null && update-desktop-database -q "$PREFIX/share/applications" || true
command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -qtf "$PREFIX/share/icons/hicolor" || true

echo "Installed $PREFIX/bin/mod-helper"
case ":$PATH:" in *":$PREFIX/bin:"*) ;; *) echo "Note: $PREFIX/bin is not on PATH" ;; esac
