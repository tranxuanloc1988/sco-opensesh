#!/bin/zsh
# Build OpenSesh.app (unsigned) for macOS Intel: release binary + Info.plist + icon +
# macdeployqt (Qt frameworks, QML modules, plugins). The offscreen platform plugin is put
# back afterwards — macdeployqt drops it, but --smoke-test and the install check need it
# (same lesson as windeployqt, Sprint 18).
#
# Usage: packaging/macos/build-app.sh [repo-root]
#   Env: QMAKE (default ~/Qt/6.10.3/macos/bin/qmake), APP (default ./OpenSesh.app)
set -euo pipefail

ROOT="${1:-$(cd "$(dirname "$0")/../.." && pwd)}"
QMAKE="${QMAKE:-$HOME/Qt/6.10.3/macos/bin/qmake}"
QTDIR="$(cd "$(dirname "$QMAKE")/.." && pwd)"
APP="${APP:-$ROOT/OpenSesh.app}"
BIN="$ROOT/target/release/opensesh-app"
VER="1.2.0"

[[ -x "$BIN" ]] || { echo "missing $BIN — cargo build --release -p opensesh-app first"; exit 1; }
[[ "$(file "$BIN")" == *x86_64* ]] || { echo "$BIN is not x86_64"; exit 1; }

rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$BIN" "$APP/Contents/MacOS/opensesh-app"
cp "$ROOT/packaging/macos/Info.plist" "$APP/Contents/Info.plist"

# Icon: render the svg at the iconset sizes and compile an icns with iconutil.
ICONSET=$(mktemp -d /tmp/opensesh-icon.XXXXXX)/icon.iconset
mkdir -p "$ICONSET"
SVG="$ROOT/crates/opensesh-app/data/icons/cc.caixa.OpenSesh.svg"
for px in 16 32 128 256 512; do
  sips -s format png -z $px $px "$SVG" --out "$ICONSET/icon_${px}x${px}.png" >/dev/null
  sips -s format png -z $((px*2)) $((px*2)) "$SVG" --out "$ICONSET/icon_${px}x${px}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/cc.caixa.OpenSesh.icns"

# Qt deployment. -qmldir points macdeployqt at the QML sources so it deploys the modules
# the app imports (the app's own QML travels inside the qrc already).
"$QTDIR/bin/macdeployqt" "$APP" -qmldir="$ROOT/crates/opensesh-app/qml" -always-overwrite

# macdeployqt drops the offscreen platform plugin; the smoke test needs it.
PLUGINS="$APP/Contents/PlugIns/platforms"
mkdir -p "$PLUGINS"
cp "$QTDIR/plugins/platforms/libqoffscreen.dylib" "$PLUGINS/"

# Smoke check the bundled app offscreen before signing.
QT_QPA_PLATFORM=offscreen "$APP/Contents/MacOS/opensesh-app" --version >/dev/null

echo "== built: $APP (unsigned)"
