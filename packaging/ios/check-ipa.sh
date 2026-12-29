#!/bin/bash
# Opens YA! Box's iPhone and iPad package in a temporary folder and checks what a phone or
# tablet would get: the app inside Payload, its program for ARM64 iPhones and iPads with the
# engine inside, the name, version and oldest system in its Info.plist (the program's own), the
# launch screen that gives it the whole screen, the icons at their sizes and the signature.
#
#   packaging/ios/check-ipa.sh [target/dist/YA-Box-<version>-<build>-iOS.ipa]
set -euo pipefail
APP="$(cd "$(dirname "$0")/../.." && pwd)"
IPA="${1:-$(ls -t "$APP"/target/dist/YA-Box-*-iOS.ipa | head -n 1)}"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' "$APP/Cargo.toml" | head -n 1)"
TMP="$(mktemp -d "${TMPDIR:-/tmp}/yabox-ipa.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT
unzip -q "$IPA" -d "$TMP"
echo "Paquete: $(basename "$IPA") ($(du -h "$IPA" | cut -f1))"

ok=1
check() {
  local what="$1"
  shift
  if "$@" >/dev/null 2>&1; then echo "✓ $what"; else echo "✗ $what"; ok=0; fi
}
BUNDLE="$TMP/Payload/YABox.app"
BIN="$BUNDLE/YABox"
PLIST="$BUNDLE/Info.plist"
get() { /usr/libexec/PlistBuddy -c "Print :$1" "$PLIST" 2>/dev/null || true; }
build_field() { { otool -l "$BIN" 2>/dev/null || true; } | awk -v f="$1" '/LC_BUILD_VERSION/ { on = 1 } on && $1 == f { print $2; exit }'; }
at_most() { [ "$(printf '%s\n%s\n' "$1" "$2" | sort -V | tail -n 1)" = "$2" ]; }
pixels() { sips -g pixelWidth "$1" 2>/dev/null | awk '/pixelWidth/ { print $2 }'; }
# The engine's version carries YA! Box's (engine/build-engine.sh writes «v1.x.y-yabox<version>»).
# (grep reads everything: with -q it would stop early and `strings`, cut off, would fail the pipe.)
has_engine() { strings -a "$BIN" | grep -- "-yabox$VERSION" >/dev/null; }

check "solo la carpeta Payload en el paquete" [ -z "$(unzip -Z1 "$IPA" | grep -v '^Payload/')" ]
check "la app está en Payload" [ -d "$BUNDLE" ]
check "el programa se puede ejecutar" [ -x "$BIN" ]
check "el programa es ARM64 ($(lipo -archs "$BIN" 2>/dev/null))" [ "$(lipo -archs "$BIN" 2>/dev/null)" = arm64 ]
# 2 is iOS (iPhone and iPad) in the program's build record; 1 would be the Mac.
check "el programa es para iPhone y iPad" [ "$(build_field platform)" = 2 ]
check "el motor va dentro del programa" has_engine
check "Info.plist correcto" plutil -lint "$PLIST"
check "se llama YA! Box (app.yabox)" [ "$(get CFBundleIdentifier)/$(get CFBundleExecutable)/$(get CFBundleDisplayName)" = "app.yabox/YABox/YA! Box" ]
check "versión $(get CFBundleShortVersionString) ($VERSION en Cargo.toml)" [ "$(get CFBundleShortVersionString)" = "${VERSION%%[-+]*}" ]
MIN="$(get MinimumOSVersion)"
MINOS="$(build_field minos)"
check "abre desde iOS $MIN (el programa pide iOS ${MINOS:-?})" at_most "${MINOS:-99}" "$MIN"
check "pantalla de inicio: usa la pantalla entera" /usr/libexec/PlistBuddy -c "Print :UILaunchScreen" "$PLIST"
check "iPhone y iPad" [ "$(get UIDeviceFamily | tr -d ' \n')" = "Array{12}" ]
for spec in "120 AppIcon60x60@2x.png" "180 AppIcon60x60@3x.png" "152 AppIcon76x76@2x~ipad.png" "167 AppIcon83.5x83.5@2x~ipad.png"; do
  set -- $spec
  check "icono $2 de $1 px" [ "$(pixels "$BUNDLE/$2")" = "$1" ]
done
check "la firma es válida" codesign --verify --strict "$BUNDLE"
if [ "$ok" = 1 ]; then echo "Todo bien."; else echo "Hay problemas."; exit 1; fi
