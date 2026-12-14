#!/bin/sh
# Builds Chekhov and adds it to your applications menu (Linux, just for you).
# To remove it, delete the three files this prints.
set -eu

cd "$(dirname "$0")/.."
prefix="${PREFIX:-$HOME/.local}"
program="$prefix/bin/chekhov-window"
entry="$prefix/share/applications/chekhov.desktop"
icon="$prefix/share/icons/hicolor/scalable/apps/chekhov.svg"

cargo build --release -p chekhov-ui
install -Dm755 target/release/chekhov-ui "$program"
install -Dm644 packaging/chekhov.svg "$icon"

mkdir -p "$(dirname "$entry")"
cat > "$entry" <<ENTRY
[Desktop Entry]
Type=Application
Name=Chekhov
Comment=A story planner that checks your continuity
Exec="$program"
Icon=chekhov
Terminal=false
Categories=Office;
ENTRY

echo "Installed. Look for Chekhov in your applications menu."
echo "  $program"
echo "  $entry"
echo "  $icon"
