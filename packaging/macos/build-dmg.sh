#!/bin/bash
# YA! Box for the Mac: builds it and its engine (rclone, from engine/rclone) for Apple Silicon and
# for Intel, joins each pair into one universal program (each Mac runs the half made for its
# processor) inside one app, and puts the app in a disk image with a shortcut to Applications:
# target/dist/YA-Box-<version>-<build>-macOS.dmg, such as «YA-Box-1.0-A20261229-1-macOS.dmg»
# (and the app itself in target/dist/macos/YA! Box.app).
#
#   packaging/macos/build-dmg.sh             builds everything first
#   packaging/macos/build-dmg.sh --no-build  uses what is already built
#
# Needs Rust (with both Mac targets), Xcode's command line tools and Go 1.26 or later (for the
# engine; a copy in .tools/go is used when there is one). The app is put together and signed by
# make-bundle.sh (APPLE_SIGNING_IDENTITY: see there).
set -euo pipefail
APP="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$APP"
# The version and the build (build.txt, as GitHub and this computer build it): TAG, SHORT…
. packaging/version.sh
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
# One program with both processors inside, and the app around it with the engine (make-bundle.sh:
# the Info.plist with the version and the build, the icons, the licences, the signature).
lipo -create -output "$STAGE/YABox" "$ARM" "$INTEL"
bash packaging/macos/make-bundle.sh "$STAGE/YABox" "$ENGINE" "$STAGE"
BUNDLE="$STAGE/YA! Box.app"

# The disk image: the app and a shortcut to Applications, to drag it there.
DMG_STAGE="$STAGE/dmg"
mkdir -p "$DMG_STAGE"
ditto "$BUNDLE" "$DMG_STAGE/YA! Box.app"
ln -s /Applications "$DMG_STAGE/Aplicaciones"
DMG="$APP/target/dist/YA-Box-$TAG-macOS.dmg"
rm -f "$DMG"
made=0
# hdiutil sometimes answers «Resource busy» for a moment (it happens on GitHub's Macs): retry.
for attempt in 1 2 3; do
  if hdiutil create -volname "YA! Box $SHORT" -srcfolder "$DMG_STAGE" -fs HFS+ -format UDZO -ov "$DMG" >/dev/null 2>"$WORK/hdiutil.log"; then
    made=1
    break
  fi
  sleep 3
done
if [ "$made" = 0 ]; then
  # Where disk images can't be attached: the file system is written straight into an image,
  # which is then compressed.
  echo "hdiutil create no pudo ($(tail -n 1 "$WORK/hdiutil.log")); se crea con makehybrid."
  hdiutil makehybrid -hfs -hfs-volume-name "YA! Box $SHORT" -default-volume-name "YA! Box $SHORT" -o "$STAGE/raw.dmg" "$DMG_STAGE" >/dev/null
  hdiutil convert "$STAGE/raw.dmg" -format UDZO -o "$DMG" >/dev/null
fi
# The app beside the image too (check-dmg.sh falls back to it where images can't be opened).
ditto "$DMG_STAGE" "$WORK/dmg"
ditto "$BUNDLE" "$WORK/YA! Box.app"
echo "Listo: $DMG ($(du -h "$DMG" | cut -f1))"
