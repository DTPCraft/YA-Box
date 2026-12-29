#!/bin/bash
# Puts YA! Box's app together and signs it: the program and its engine (rclone, from
# engine/rclone) inside «YA! Box.app», with its Info.plist (the version and its build,
# packaging/version.sh), its icons (the .icns and the layered icon of macOS 26), the licences and
# its languages. Used by build-dmg.sh (the universal app in the .dmg) and install-app.sh (the app
# for this Mac, installed in Applications).
#
#   packaging/macos/make-bundle.sh <program> <engine> <folder>   makes <folder>/YA! Box.app
#
# The folder should be a temporary one: in a folder iCloud keeps (such as Documents) macOS adds
# Finder information to the app while it is signed, which codesign refuses.
#
# Signing: with APPLE_SIGNING_IDENTITY (a "Developer ID Application: …" certificate in the
# keychain) the app and its engine are signed with it; otherwise they get an ad-hoc signature,
# which every Mac needs to open them, and macOS asks once before opening the app.
set -euo pipefail
PROGRAM="$1"
ENGINE="$2"
OUT="$3"
APP="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$APP"
. packaging/version.sh

BUNDLE="$OUT/YA! Box.app"
mkdir -p "$BUNDLE/Contents/MacOS" "$BUNDLE/Contents/Resources"
# The program (its name is the Info.plist's CFBundleExecutable), and the engine beside it, where
# YA! Box looks for it.
EXE="$(/usr/libexec/PlistBuddy -c "Print CFBundleExecutable" packaging/macos/Info.plist)"
cp "$PROGRAM" "$BUNDLE/Contents/MacOS/$EXE"
cp "$ENGINE" "$BUNDLE/Contents/MacOS/yabox-engine"
chmod 755 "$BUNDLE/Contents/MacOS/$EXE" "$BUNDLE/Contents/MacOS/yabox-engine"
echo "Programa: $(lipo -archs "$BUNDLE/Contents/MacOS/$EXE"); motor: $(lipo -archs "$BUNDLE/Contents/MacOS/yabox-engine")"

# The version (1.0.0) and the build's number for macOS (digits and dots: 20261229.1); the About
# window shows «Versión 1.0 (Build A20261229-1)».
cp packaging/macos/Info.plist "$BUNDLE/Contents/Info.plist"
/usr/libexec/PlistBuddy -c "Set :CFBundleShortVersionString $VERSION" "$BUNDLE/Contents/Info.plist"
/usr/libexec/PlistBuddy -c "Set :CFBundleVersion $APPLE_BUILD" "$BUNDLE/Contents/Info.plist"
plutil -lint "$BUNDLE/Contents/Info.plist" >/dev/null
cp assets/icons-app/yabox.icns "$BUNDLE/Contents/Resources/AppIcon.icns"
# The layered icon (assets/icons-app/YABox.icon, made by `YABox --write-icons`): from it macOS 26
# makes the icon's dark, tinted and clear looks by itself. Compiled by Xcode's actool into
# Assets.car; the .icns above stays for older systems.
if xcrun --find actool >/dev/null 2>&1; then
  ACT="$OUT/actool"
  mkdir -p "$ACT"
  if xcrun actool --compile "$ACT" --platform macosx --minimum-deployment-target 13.0 --app-icon YABox \
      --output-partial-info-plist "$ACT/partial.plist" assets/icons-app/YABox.icon >"$ACT/actool.log" 2>&1 && [ -f "$ACT/Assets.car" ]; then
    cp "$ACT/Assets.car" "$BUNDLE/Contents/Resources/Assets.car"
    /usr/libexec/PlistBuddy -c "Add :CFBundleIconName string YABox" "$BUNDLE/Contents/Info.plist"
    echo "Icono por capas: claro, oscuro, tintado y transparente (macOS 26)."
  else
    echo "actool no pudo compilar el icono por capas; queda el .icns ($(tail -n 1 "$ACT/actool.log"))."
  fi
fi
# rclone's licence travels with its program (MIT asks for it in every copy).
cp engine/rclone/COPYING "$BUNDLE/Contents/Resources/LICENSE-rclone.txt"
cp assets/icons/LICENSE-lucide.txt "$BUNDLE/Contents/Resources/LICENSE-lucide.txt"
# One .lproj folder for each language YA! Box speaks: macOS gives its own panels (Open, Save) in
# the system's language only when the app says it has that language.
for L in es en; do
  mkdir -p "$BUNDLE/Contents/Resources/$L.lproj"
  printf '"CFBundleDisplayName" = "YA! Box";\n"CFBundleName" = "YA! Box";\n' > "$BUNDLE/Contents/Resources/$L.lproj/InfoPlist.strings"
done
xattr -cr "$BUNDLE"

ID="$(/usr/libexec/PlistBuddy -c "Print CFBundleIdentifier" "$BUNDLE/Contents/Info.plist")"
if [ -n "${APPLE_SIGNING_IDENTITY:-}" ]; then
  codesign --force --options runtime --timestamp --sign "$APPLE_SIGNING_IDENTITY" -i "$ID.engine" "$BUNDLE/Contents/MacOS/yabox-engine"
  codesign --force --options runtime --timestamp --sign "$APPLE_SIGNING_IDENTITY" "$BUNDLE"
  echo "Firmada con: $APPLE_SIGNING_IDENTITY"
else
  # The engine first (code inside the app), then the app; each named by its identifier, so macOS
  # keeps what it allowed when a new version replaces them.
  codesign --force --sign - -i "$ID.engine" "$BUNDLE/Contents/MacOS/yabox-engine"
  codesign --force --sign - -i "$ID" -r="designated => identifier \"$ID\"" "$BUNDLE"
  echo "Firma local (ad hoc): macOS preguntará una vez antes de abrirla."
fi
codesign --verify --strict "$BUNDLE"
echo "App: YA! Box $LABEL"
