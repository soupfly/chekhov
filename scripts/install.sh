#!/bin/sh
# Builds Chekhov and adds it to your applications menu (Linux, just for you).
# To remove it, delete the two files this prints.
set -eu

cd "$(dirname "$0")/.."
prefix="${PREFIX:-$HOME/.local}"
program="$prefix/bin/chekhov-window"
entry="$prefix/share/applications/chekhov.desktop"

cargo build --release -p chekhov-ui
install -Dm755 target/release/chekhov-ui "$program"

mkdir -p "$(dirname "$entry")"
cat > "$entry" <<ENTRY
[Desktop Entry]
Type=Application
Name=Chekhov
Comment=A story planner that checks your continuity
Exec="$program"
Icon=accessories-text-editor
Terminal=false
Categories=Office;
ENTRY

echo "Installed. Look for Chekhov in your applications menu."
echo "  $program"
echo "  $entry"
