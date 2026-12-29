#!/bin/sh
# YA! Box for Android (from Linux or a Mac): one .apk for ARM64 phones and tablets and for x86_64
# devices and emulators (Android 8 or later); Android installs the part for its processor:
# target/dist/YABox-<version>-Android.apk. The engine for each processor goes inside
# (engine/build-engine.sh android arm64|amd64, built first when it isn't there).
#
#   packaging/android/build-apk.sh
#
# Needs (once): Rust (https://rustup.rs); Go 1.26 or later (https://go.dev/dl/) for the engine;
# the Android SDK and NDK, for example from Android Studio (SDK Manager › SDK Tools › NDK) or with
#   sdkmanager "platforms;android-34" "build-tools;34.0.0" "ndk;27.2.12479018"
# Java (JDK 17) to sign it; and ANDROID_HOME (the SDK's folder) and, when the NDK isn't inside the
# SDK, ANDROID_NDK_ROOT.
#
# Signing: with CARGO_APK_RELEASE_KEYSTORE and CARGO_APK_RELEASE_KEYSTORE_PASSWORD (a permanent key,
# needed for Google Play) it uses them; otherwise this computer's Android debug key, made the first
# time as Android Studio makes it (for installing and testing).
set -e
APP="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$APP"
export PATH="$HOME/.cargo/bin:$PATH"
command -v cargo >/dev/null 2>&1 || { echo "No encuentro Rust (cargo). Instálalo desde https://rustup.rs"; exit 1; }

# The Android SDK and NDK.
if [ -z "${ANDROID_HOME:-}" ]; then
  for d in "${ANDROID_SDK_ROOT:-}" "$HOME/Library/Android/sdk" "$HOME/Android/Sdk"; do
    if [ -n "$d" ] && [ -d "$d" ]; then ANDROID_HOME="$d"; break; fi
  done
fi
[ -d "${ANDROID_HOME:-}" ] || { echo "No encuentro el SDK de Android. Define ANDROID_HOME."; exit 1; }
if [ -z "${ANDROID_NDK_ROOT:-}" ] || [ ! -d "$ANDROID_NDK_ROOT" ]; then
  ANDROID_NDK_ROOT=$(ls -d "$ANDROID_HOME"/ndk/* 2>/dev/null | sort -V | tail -1)
fi
[ -d "$ANDROID_NDK_ROOT" ] || { echo "No encuentro el NDK de Android. Instálalo con el SDK Manager o define ANDROID_NDK_ROOT."; exit 1; }
export ANDROID_HOME ANDROID_SDK_ROOT="$ANDROID_HOME" ANDROID_NDK_ROOT ANDROID_NDK_HOME="$ANDROID_NDK_ROOT"
echo "SDK: $ANDROID_HOME"
echo "NDK: $ANDROID_NDK_ROOT"

# The engine for each processor.
for pair in "arm64 arm64-v8a" "amd64 x86_64"; do
  set -- $pair
  [ -f "engine/bin/android/$2/libyaboxengine.so" ] || sh engine/build-engine.sh android "$1"
done

# Android's processors for Rust and the tool that makes the .apk.
rustup target add aarch64-linux-android x86_64-linux-android
command -v cargo-apk >/dev/null 2>&1 || cargo install cargo-apk --version 0.10.0 --locked

# The version and the build (build.txt): TAG, «1.0-A20261229-1».
. packaging/version.sh
if [ -z "${CARGO_APK_RELEASE_KEYSTORE:-}" ]; then
  KS="$HOME/.android/debug.keystore"
  if [ ! -f "$KS" ]; then
    command -v keytool >/dev/null 2>&1 || { echo "Falta Java (keytool) para firmar el .apk."; exit 1; }
    mkdir -p "$HOME/.android"
    keytool -genkeypair -v -keystore "$KS" -storepass android -keypass android -alias androiddebugkey \
      -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Android Debug,O=Android,C=US" >/dev/null
  fi
  export CARGO_APK_RELEASE_KEYSTORE="$KS"
  export CARGO_APK_RELEASE_KEYSTORE_PASSWORD="android"
fi
# Without --target it builds every processor in mobile/Cargo.toml (ARM64 and x64) into one APK.
cargo apk build -p yabox-mobile --release
mkdir -p target/dist
cp target/release/apk/YABox.apk "target/dist/YA-Box-$TAG-Android.apk"
echo ""
echo "Listo: target/dist/YA-Box-$TAG-Android.apk"
echo "Para instalarlo en un teléfono conectado por USB (con depuración USB activada):"
echo "  $ANDROID_HOME/platform-tools/adb install -r target/dist/YA-Box-$TAG-Android.apk"
