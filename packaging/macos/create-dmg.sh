#!/bin/zsh
# Create OpenSesh-<ver>-macos-intel.dmg from a signed+stapled OpenSesh.app: a plain
# read-only dmg with the app and an Applications symlink (drag-install), plus
# SHA256SUMS.txt next to it.
#
# Usage: create-dmg.sh <signed OpenSesh.app> [output-dir]
set -euo pipefail

APP="$1"
OUT="${2:-.}"
VER="$(/usr/libexec/PlistBuddy -c 'Print CFBundleShortVersionString' "$APP/Contents/Info.plist")"
NAME="OpenSesh-${VER}-macos-intel"
WORK=$(mktemp -d /tmp/opensesh-dmg.XXXXXX)

mkdir -p "$WORK/dmg"
cp -R "$APP" "$WORK/dmg/"
ln -s /Applications "$WORK/dmg/Applications"

hdiutil create -volname "OpenSesh" -srcfolder "$WORK/dmg" -ov -format UDZO "$OUT/$NAME.dmg"
shasum -a 256 "$OUT/$NAME.dmg" > "$OUT/$NAME.dmg.sha256"

rm -rf "$WORK"
echo "== $OUT/$NAME.dmg"
cat "$OUT/$NAME.dmg.sha256"
