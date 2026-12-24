#!/bin/sh
# Builds the patcher for Windows and Linux into release/. The AppImage only runs on systems as
# new as this one, so publish the one from GitHub (release.yml).
set -e
cd "$(dirname "$0")/.."
# keep the builder's home folder out of the published programs
export RUSTFLAGS="--remap-path-prefix=$HOME=~"
[ -d node_modules ] || npm ci
mkdir -p release
rm -rf target/release/bundle/appimage
npx tauri build --bundles appimage
scripts/build-windows.sh
exe=target/win/x86_64-pc-windows-msvc/release/yw4-patcher.exe
scripts/check-standalone.sh "$exe"
cp "$exe" release/
cp target/release/bundle/appimage/*.AppImage release/yw4-patcher.AppImage
ls -l release
