#!/bin/bash
# YA! Box for iPhone and iPad (ARM64, iOS and iPadOS 15 or later), from a Mac with Xcode: the
# app package target/dist/YA-Box-<version>-<build>-iOS.ipa, such as YA-Box-1.0-A20261229-1-iOS.ipa
# (packaging/version.sh). The engine goes inside the app (an iOS app
# can't start programs): engine/build-engine.sh ios builds it first when it isn't there.
#
#   packaging/ios/build-ipa.sh             builds it first
#   packaging/ios/build-ipa.sh --no-build  uses the program already built
#
# It carries an ad-hoc signature: AltStore, Sideloadly or TrollStore install it on an iPhone or
# iPad, and Xcode or Apple Configurator with an Apple account (the free one works for your own
# devices); the App Store needs Apple's developer account.
set -euo pipefail
APP="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$APP"
export PATH="$HOME/.cargo/bin:$PATH"
command -v cargo >/dev/null 2>&1 || { echo "No encuentro Rust (cargo). Instálalo desde https://rustup.rs" >&2; exit 1; }
# The version and the build (build.txt): VERSION, APPLE_BUILD, TAG…
. packaging/version.sh
TARGET=aarch64-apple-ios
BIN="target/$TARGET/release/YABox"
# The oldest system it opens on, the same for the program and for its Info.plist.
IPHONEOS_DEPLOYMENT_TARGET="$(/usr/libexec/PlistBuddy -c 'Print :MinimumOSVersion' packaging/ios/Info.plist)"
export IPHONEOS_DEPLOYMENT_TARGET

if [ "${1:-}" != "--no-build" ]; then
  xcrun --sdk iphoneos --show-sdk-path >/dev/null 2>&1 || { echo "Falta el SDK de iPhone y iPad: instala Xcode." >&2; exit 1; }
  if [ ! -f engine/bin/ios-arm64/libyaboxengine.a ]; then
    sh engine/build-engine.sh ios
  fi
  rustup target add "$TARGET" >/dev/null 2>&1 || true
  cargo build --release --target "$TARGET"
fi
[ -f "$BIN" ] || { echo "Falta $BIN: compílalo primero (sin --no-build)." >&2; exit 1; }

WORK="$APP/target/dist/ios"
rm -rf "$WORK"
BUNDLE="$WORK/Payload/YABox.app"
mkdir -p "$BUNDLE"
cp "$BIN" "$BUNDLE/YABox"
chmod 755 "$BUNDLE/YABox"
cp packaging/ios/Info.plist "$BUNDLE/Info.plist"
# iOS wants up to three numbers in each (the version 1.0.0; the build's date and number,
# 20261229.1: the About window shows «Versión 1.0 (Build A20261229-1)»).
NUMBER="${VERSION%%[-+]*}"
/usr/libexec/PlistBuddy -c "Set :CFBundleShortVersionString $NUMBER" -c "Set :CFBundleVersion $APPLE_BUILD" "$BUNDLE/Info.plist"
plutil -lint "$BUNDLE/Info.plist" >/dev/null
printf 'APPL????' > "$BUNDLE/PkgInfo"
# The icon at the sizes its Info.plist names (iPhone 60 points at 2x and 3x, iPad 76 and 83.5
# points at 2x), scaled by macOS from YA! Box's own icon (`YABox --write-icons` draws it:
# yabox-ios-1024.png, kept here as AppIcon-1024.png).
for spec in "120 AppIcon60x60@2x.png" "180 AppIcon60x60@3x.png" "152 AppIcon76x76@2x~ipad.png" "167 AppIcon83.5x83.5@2x~ipad.png"; do
  set -- $spec
  sips -z "$1" "$1" packaging/ios/AppIcon-1024.png --out "$BUNDLE/$2" >/dev/null
done
# The layered icon (assets/icons-app/YABox.icon, as the Mac's): iOS and iPadOS 26 make its dark and
# tinted looks from it. Xcode's actool compiles it when this Mac has iOS's simulator runtime;
# without it, the PNGs above are the icon.
ACT="$WORK/actool"
mkdir -p "$ACT"
if xcrun actool --compile "$ACT" --platform iphoneos --minimum-deployment-target "$IPHONEOS_DEPLOYMENT_TARGET" --app-icon YABox \
    --target-device iphone --target-device ipad --output-partial-info-plist "$ACT/partial.plist" assets/icons-app/YABox.icon >"$ACT/actool.log" 2>&1 && [ -f "$ACT/Assets.car" ]; then
  cp "$ACT/Assets.car" "$BUNDLE/Assets.car"
  /usr/libexec/PlistBuddy -c "Set :CFBundleIcons:CFBundlePrimaryIcon:CFBundleIconName YABox" -c "Set :CFBundleIcons~ipad:CFBundlePrimaryIcon:CFBundleIconName YABox" "$BUNDLE/Info.plist"
  echo "Icono por capas: claro, oscuro y tintado (iOS 26)."
else
  echo "actool no pudo compilar el icono por capas; quedan los PNG ($(tail -n 1 "$ACT/actool.log"))."
fi
rm -rf "$ACT"

codesign --force --sign - "$BUNDLE"
codesign --verify --strict "$BUNDLE"

IPA="$APP/target/dist/YA-Box-$TAG-iOS.ipa"
rm -f "$IPA"
(cd "$WORK" && zip -qry "$IPA" Payload)
echo "Listo: $IPA ($(du -h "$IPA" | cut -f1))"
