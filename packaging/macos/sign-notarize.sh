#!/bin/zsh
# Sign + notarize + staple OpenSesh.app on the signing Mac (reuses the SCO pipeline:
# Developer ID Application: SCO VIETNAM COMPANY LIMITED (3XV4RW8S36), notary API key
# ~/scohos/AuthKey_956BW695HX.p8). Same flow as ~/scohos-sign/sign_notarize.sh but with
# OpenSesh entitlements — a terminal can't run sandboxed.
#
# Usage: sign-notarize.sh <path-to-OpenSesh.app-or-zip> [output-final.zip]
set -euo pipefail

IDENT="Developer ID Application: SCO VIETNAM COMPANY LIMITED (3XV4RW8S36)"
KEY=~/scohos/AuthKey_956BW695HX.p8
KEYID=956BW695HX
ISSUER=88e08ee5-ba3e-4e2f-a117-89d7a5d3c801
ENT="$(cd "$(dirname "$0")" && pwd)/Release.entitlements"
WORK=$(mktemp -d /tmp/scosign.XXXXXX)

INPUT="$1"
FINAL="${2:-$PWD/final-signed.zip}"

if [[ "$INPUT" == *.zip ]]; then
  ditto -x -k "$INPUT" "$WORK"
  APP=$(find "$WORK" -maxdepth 2 -name "*.app" | head -1)
else
  cp -R "$INPUT" "$WORK"/ && APP="$WORK/$(basename "$INPUT")"
fi
[[ -d "$APP" ]] || { echo "no .app found in $INPUT"; exit 1; }
rm -f "$APP/Contents/_CodeSignature/CodeResources"

find "$APP" -depth \( -name "*.framework" -o -name "*.bundle" -o -name "*.dylib" -o -name "*.appex" -o -name "*.xpc" -o -name "*.app" \) | while read -r i; do
  codesign -s "$IDENT" --options runtime --timestamp --force "$i"
done
# Anything else executable (helpers, the main binary).
find "$APP/Contents/MacOS" -type f -perm +111 2>/dev/null | while read -r i; do
  codesign -s "$IDENT" --options runtime --timestamp --force "$i"
done
codesign -s "$IDENT" --options runtime --timestamp --force --entitlements "$ENT" "$APP"
codesign -vvv --deep --strict "$APP" || { echo "SIGN VERIFY FAIL"; exit 1; }
echo "== signed: $APP"

cd "$WORK" && ditto -c -k --keepParent "$(basename "$APP")" submit.zip
xcrun notarytool submit submit.zip --key "$KEY" --key-id "$KEYID" --issuer "$ISSUER" --wait
xcrun stapler staple "$APP"

cd "$WORK" && ditto -c -k --keepParent "$(basename "$APP")" "$FINAL"
spctl -a -vv "$APP" && echo "== DONE: $FINAL"
