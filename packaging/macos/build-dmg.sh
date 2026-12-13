#!/bin/bash
# YA! Box for the Mac: builds it and its engine (rclone, from engine/rclone) for Apple Silicon and
# for Intel, joins each pair into one universal program (each Mac runs the half made for its
# processor) inside one app, and puts the app in a disk image with a shortcut to Applications:
# target/dist/YA-Box-<version>-macOS.dmg (and the app itself in target/dist/macos/YA! Box.app).
#
#   packaging/macos/build-dmg.sh             builds everything first
#   packaging/macos/build-dmg.sh --no-build  uses what is already built
#
# Needs Rust (with both Mac targets), Xcode's command line tools and Go 1.26 or later (for the
# engine; a copy in .tools/go is used when there is one).
#
# Signing: with APPLE_SIGNING_IDENTITY (a "Developer ID Application: …" certificate in the
# keychain) the app and its engine are signed with it; otherwise they get an ad-hoc signature,
# which every Mac needs to open them, and macOS asks once before opening the app.
set -euo pipefail
APP="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$APP"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)"
ARM=target/aarch64-apple-darwin/release/YABox
INTEL=target/x86_64-apple-darwin/release/YABox
ENGINE=engine/bin/darwin-universal/yabox-engine
# macOS 13 Ventura or newer, Intel and Apple Silicon (Info.plist: LSMinimumSystemVersion).
export MACOSX_DEPLOYMENT_TARGET=13.0

if [ "${1:-}" != "--no-build" ]; then
  for t in aarch64-apple-darwin x86_64-apple-darwin; do
    rustup target add "$t" >/dev/null 2>&1 || true
    cargo build --release --target "$t"
  done
  bash engine/build-engine.sh darwin universal
fi
for b in "$ARM" "$INTEL" "$ENGINE"; do
  [ -x "$b" ] || { echo "Falta $b: compílalo primero (sin --no-build)." >&2; exit 1; }
done

WORK="$APP/target/dist/macos"
rm -rf "$WORK"
mkdir -p "$WORK"
# The app is put together and signed in a temporary folder: in a folder iCloud keeps (such as
# Documents) macOS adds Finder information to it while it is signed, which codesign refuses.
STAGE="$(mktemp -d "${TMPDIR:-/tmp}/yabox-dmg.XXXXXX")"
trap 'rm -rf "$STAGE"' EXIT
BUNDLE="$STAGE/YA! Box.app"
mkdir -p "$BUNDLE/Contents/MacOS" "$BUNDLE/Contents/Resources"

# One program with both processors inside (its name is the Info.plist's CFBundleExecutable), and
# the engine beside it, where YA! Box looks for it.
EXE="$(/usr/libexec/PlistBuddy -c "Print CFBundleExecutable" packaging/macos/Info.plist)"
lipo -create -output "$BUNDLE/Contents/MacOS/$EXE" "$ARM" "$INTEL"
cp "$ENGINE" "$BUNDLE/Contents/MacOS/yabox-engine"
chmod 755 "$BUNDLE/Contents/MacOS/$EXE" "$BUNDLE/Contents/MacOS/yabox-engine"
echo "Programa universal: $(lipo -archs "$BUNDLE/Contents/MacOS/$EXE"); motor: $(lipo -archs "$BUNDLE/Contents/MacOS/yabox-engine")"

cp packaging/macos/Info.plist "$BUNDLE/Contents/Info.plist"
/usr/libexec/PlistBuddy -c "Set :CFBundleShortVersionString $VERSION" "$BUNDLE/Contents/Info.plist"
/usr/libexec/PlistBuddy -c "Set :CFBundleVersion $VERSION" "$BUNDLE/Contents/Info.plist"
plutil -lint "$BUNDLE/Contents/Info.plist" >/dev/null
cp assets/icons-app/yabox.icns "$BUNDLE/Contents/Resources/AppIcon.icns"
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

# The disk image: the app and a shortcut to Applications, to drag it there.
DMG_STAGE="$STAGE/dmg"
mkdir -p "$DMG_STAGE"
ditto "$BUNDLE" "$DMG_STAGE/YA! Box.app"
ln -s /Applications "$DMG_STAGE/Aplicaciones"
DMG="$APP/target/dist/YA-Box-$VERSION-macOS.dmg"
rm -f "$DMG"
made=0
# hdiutil sometimes answers «Resource busy» for a moment (it happens on GitHub's Macs): retry.
for attempt in 1 2 3; do
  if hdiutil create -volname "YA! Box $VERSION" -srcfolder "$DMG_STAGE" -fs HFS+ -format UDZO -ov "$DMG" >/dev/null 2>"$WORK/hdiutil.log"; then
    made=1
    break
  fi
  sleep 3
done
if [ "$made" = 0 ]; then
  # Where disk images can't be attached: the file system is written straight into an image,
  # which is then compressed.
  echo "hdiutil create no pudo ($(tail -n 1 "$WORK/hdiutil.log")); se crea con makehybrid."
  hdiutil makehybrid -hfs -hfs-volume-name "YA! Box $VERSION" -default-volume-name "YA! Box $VERSION" -o "$STAGE/raw.dmg" "$DMG_STAGE" >/dev/null
  hdiutil convert "$STAGE/raw.dmg" -format UDZO -o "$DMG" >/dev/null
fi
# The app beside the image too (check-dmg.sh falls back to it where images can't be opened).
ditto "$DMG_STAGE" "$WORK/dmg"
ditto "$BUNDLE" "$WORK/YA! Box.app"
echo "Listo: $DMG ($(du -h "$DMG" | cut -f1))"
