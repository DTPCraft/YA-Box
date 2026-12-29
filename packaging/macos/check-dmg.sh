#!/bin/bash
# Opens YA! Box's disk image read-only (without showing it in the Finder) and checks what a person
# would get: the universal app and engine (Apple Silicon and Intel), their signature, the version,
# the icon, the shortcut to Applications, and that the engine starts from inside the app
# (--selftest: it answers, says how it mounts, and stops). It always closes the image again.
#
#   packaging/macos/check-dmg.sh [target/dist/YA-Box-<version>-<build>-macOS.dmg]
#
# Where disk images can't be opened it checks the folder build-dmg.sh put into the image instead,
# and says so; with CHECK_DMG_STRICT=1 (the GitHub build) the image itself must open.
set -euo pipefail
APP="$(cd "$(dirname "$0")/../.." && pwd)"
DMG="${1:-$(ls -t "$APP"/target/dist/YA-Box-*-macOS.dmg | head -n 1)}"
MNT="$APP/target/dist/macos/mnt"
mkdir -p "$MNT"
if hdiutil attach -readonly -nobrowse -noautoopen -mountpoint "$MNT" "$DMG" >/dev/null 2>"$APP/target/dist/macos/attach.log"; then
  trap 'hdiutil detach "$MNT" >/dev/null 2>&1 || hdiutil detach -force "$MNT" >/dev/null 2>&1' EXIT
  ROOT="$MNT"
  echo "Imagen abierta: $(basename "$DMG")"
elif [ "${CHECK_DMG_STRICT:-0}" = 1 ]; then
  echo "No se pudo abrir la imagen: $(tail -n 1 "$APP/target/dist/macos/attach.log")" >&2
  exit 1
else
  ROOT="$APP/target/dist/macos/dmg"
  echo "No se pudo abrir la imagen aquí ($(tail -n 1 "$APP/target/dist/macos/attach.log")): se comprueba la carpeta que se metió en ella."
fi
ok=1
check() { if eval "$2"; then echo "✓ $1"; else echo "✗ $1"; ok=0; fi; }
BUNDLE="$ROOT/YA! Box.app"
BIN="$BUNDLE/Contents/MacOS/YABox"
ENG="$BUNDLE/Contents/MacOS/yabox-engine"
check "la app está en la imagen" "[ -d '$BUNDLE' ]"
check "el programa se puede ejecutar" "[ -x '$BIN' ]"
check "el programa lleva Apple Silicon e Intel ($(lipo -archs "$BIN" 2>/dev/null))" "lipo -archs '$BIN' | grep -q arm64 && lipo -archs '$BIN' | grep -q x86_64"
check "el motor lleva Apple Silicon e Intel ($(lipo -archs "$ENG" 2>/dev/null))" "lipo -archs '$ENG' | grep -q arm64 && lipo -archs '$ENG' | grep -q x86_64"
check "la firma es válida" "codesign --verify --strict '$BUNDLE' 2>/dev/null"
check "$("$BIN" --version 2>/dev/null) arranca en este Mac ($(uname -m))" "'$BIN' --version 2>/dev/null | grep -q '^YA! Box '"
# The version and build it says are the project's (Cargo.toml and build.txt), as in the image's name.
LABEL="$(cd "$APP" && . packaging/version.sh && echo "$LABEL")"
check "versión y build: $LABEL" "'$BIN' --version 2>/dev/null | grep -qF '$LABEL'"
# The engine's own check, with its settings in a folder of its own (nothing of the person's).
HOME_TEST="$(mktemp -d "${TMPDIR:-/tmp}/yabox-check.XXXXXX")"
check "el motor arranca desde la app ($("$ENG" version 2>/dev/null | head -n 1))" "YABOX_HOME='$HOME_TEST' '$BIN' --selftest >/dev/null 2>&1"
rm -rf "$HOME_TEST"
check "el icono está" "[ -s '$BUNDLE/Contents/Resources/AppIcon.icns' ]"
# The layered icon (light, dark, tinted and clear on macOS 26), when the Mac that built it had
# Xcode's actool: named in the Info.plist, with its dark look inside.
if [ -f "$BUNDLE/Contents/Resources/Assets.car" ]; then
  check "icono por capas con su versión oscura" "/usr/libexec/PlistBuddy -c 'Print :CFBundleIconName' '$BUNDLE/Contents/Info.plist' | grep -q YABox && assetutil --info '$BUNDLE/Contents/Resources/Assets.car' | grep -q NSAppearanceNameDarkAqua"
fi
check "la licencia de rclone va dentro" "[ -s '$BUNDLE/Contents/Resources/LICENSE-rclone.txt' ]"
check "el acceso a Aplicaciones apunta a /Applications" "[ \"\$(readlink '$ROOT/Aplicaciones')\" = /Applications ]"
if [ "$ok" = 1 ]; then echo "Todo bien."; else echo "Hay problemas."; exit 1; fi
