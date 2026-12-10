#!/bin/sh
# Builds a single-file Linux download in dist/.
# Set APPIMAGETOOL to the path of appimagetool; without it, this stops after
# assembling dist/AppDir.
set -eu

cd "$(dirname "$0")/.."
version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"

cargo build --release -p chekhov-ui

rm -rf dist/AppDir
install -Dm755 target/release/chekhov-ui dist/AppDir/usr/bin/chekhov-ui
install -Dm644 packaging/chekhov.desktop dist/AppDir/chekhov.desktop
install -Dm644 packaging/chekhov.svg dist/AppDir/chekhov.svg
install -Dm644 LICENSE-MIT dist/AppDir/usr/share/doc/chekhov/LICENSE-MIT
install -Dm644 LICENSE-APACHE dist/AppDir/usr/share/doc/chekhov/LICENSE-APACHE
ln -s usr/bin/chekhov-ui dist/AppDir/AppRun

if [ -z "${APPIMAGETOOL:-}" ]; then
    echo "Assembled dist/AppDir. Set APPIMAGETOOL to make the AppImage."
    exit 0
fi

output="dist/Chekhov-$version-x86_64.AppImage"
ARCH=x86_64 "$APPIMAGETOOL" dist/AppDir "$output"
echo "Made $output"
