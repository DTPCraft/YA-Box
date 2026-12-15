#!/bin/sh
# YA! Box's engine: rclone, built from its own source in engine/rclone (copied from
# https://github.com/rclone/rclone, version in engine/rclone/VERSION, MIT licence in
# engine/rclone/COPYING). YA! Box starts it in the background and talks to it on this computer
# only (its remote control, with a password made at each start).
#
#   engine/build-engine.sh                    # for this computer
#   engine/build-engine.sh linux arm64        # for another system and processor
#   engine/build-engine.sh darwin universal   # macOS: Apple Silicon and Intel in one program
#   engine/build-engine.sh android arm64      # Android (arm64 or amd64), with the Android NDK
#   engine/build-engine.sh ios                # iPhone and iPad, built into the app (needs Xcode)
#
# The program lands in engine/bin/<system>-<processor>/yabox-engine (yabox-engine.exe on
# Windows): YA! Box looks for it there while developing, and the installer scripts take it from
# there. Android's goes to engine/bin/android/<arm64-v8a|x86_64>/libyaboxengine.so (a program
# named like a library, so Android installs it where an app may run programs); the iPhone and
# iPad one is a library, engine/bin/ios-arm64/libyaboxengine.a, linked into YA! Box (an iOS app
# can't start programs). Needs Go 1.26 or later (https://go.dev/dl/); a copy in .tools/go is used
# when there is one.
#
# How each system mounts the clouds as disks:
# - Windows: WinFsp (the installer offers it), through rclone's cmount; no C compiler needed.
# - macOS: the Mac's own NFS client (nfsmount), with nothing to install; and macFUSE or FUSE-T when
#   they are installed (cmount, which needs cgo and the FUSE headers at build time: set
#   FUSE_INCLUDE to their folder if they aren't in /usr/local/include/fuse).
# - Linux: FUSE (the fuse3 package), pure Go.
# - Android, iPhone and iPad: no disks (the systems don't let apps add them); YA! Box browses,
#   syncs and searches the clouds through the engine.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
if [ -x "$root/.tools/go/bin/go" ]; then
  PATH="$root/.tools/go/bin:$PATH"
  export PATH
fi
# Go's downloads and its build cache stay in Go's own places on the computer (~/go and the user's
# cache folder, which the system may empty), not in the project: they took gigabytes there.
GOTOOLCHAIN=local
GOFLAGS=-modcacherw
export GOTOOLCHAIN GOFLAGS
if ! command -v go >/dev/null 2>&1; then
  echo "Falta Go 1.26 o posterior: https://go.dev/dl/" >&2
  exit 1
fi
goos=${1:-$(go env GOOS)}
goarch=${2:-$(go env GOARCH)}
rclone_version=$(sed -n 's/^var VersionTag = "\(.*\)"/\1/p' "$here/rclone/fs/versiontag.go")
yabox_version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -1)
# The oldest iOS and Android the app opens on (packaging/ios/Info.plist, mobile/Cargo.toml).
ios_min=15.0
android_api=26

exe_name() {
  if [ "$1" = windows ]; then echo yabox-engine.exe; else echo yabox-engine; fi
}

# The Android NDK: ANDROID_NDK_HOME (or _ROOT), else the newest one in the Android SDK.
find_ndk() {
  for v in "${ANDROID_NDK_HOME:-}" "${ANDROID_NDK_ROOT:-}" "${ANDROID_NDK:-}"; do
    if [ -n "$v" ] && [ -d "$v/toolchains/llvm" ]; then
      echo "$v"
      return
    fi
  done
  for sdk in "${ANDROID_HOME:-}" "${ANDROID_SDK_ROOT:-}" "$HOME/Library/Android/sdk" "$HOME/Android/Sdk"; do
    if [ -n "$sdk" ] && [ -d "$sdk/ndk" ]; then
      newest=$(ls "$sdk/ndk" | sort -V | tail -n 1)
      if [ -n "$newest" ] && [ -d "$sdk/ndk/$newest/toolchains/llvm" ]; then
        echo "$sdk/ndk/$newest"
        return
      fi
    fi
  done
}

build_one() {
  os=$1
  arch=$2
  out=$3
  tags=""
  cgo=0
  cc=${CC:-cc}
  mode=""
  pkg=.
  case "$os" in
    windows) tags="cmount" ;;
    darwin)
      inc=""
      for d in "${FUSE_INCLUDE:-}" /usr/local/include/fuse /usr/local/include/osxfuse/fuse "$here/fuse-headers"; do
        if [ -n "$d" ] && [ -f "$d/fuse.h" ]; then
          inc=$d
          break
        fi
      done
      if [ -n "$inc" ] && [ "$(uname -s)" = Darwin ]; then
        tags="cmount"
        cgo=1
        a=$arch
        [ "$a" = amd64 ] && a=x86_64
        cc="clang -arch $a -mmacosx-version-min=13.0"
        # The compiler's flags are split at spaces: the headers go to a folder whose path has none
        # (the project's may, «Craft Anything/YA! Box»).
        incdir=$(mktemp -d "${TMPDIR:-/tmp}/yabox-fuse.XXXXXX")
        cp "$inc"/*.h "$incdir/"
        CGO_CFLAGS="-I$incdir -O2"
        export CGO_CFLAGS
      else
        echo "Sin las cabeceras de macFUSE/FUSE-T: el motor montará con el NFS del Mac (nfsmount)." >&2
      fi
      ;;
    android)
      # With the NDK's compiler (cgo): Android's own name lookup (DNS) and certificates work.
      ndk=$(find_ndk)
      if [ -z "$ndk" ]; then
        echo "Falta el NDK de Android: instálalo con Android Studio (SDK Manager ▸ NDK) o pon ANDROID_NDK_HOME." >&2
        exit 1
      fi
      case "$arch" in
        arm64) triple=aarch64-linux-android ;;
        amd64) triple=x86_64-linux-android ;;
        *) echo "Android: arm64 o amd64" >&2; exit 1 ;;
      esac
      host=$(uname -s | tr '[:upper:]' '[:lower:]')-x86_64
      cc="$ndk/toolchains/llvm/prebuilt/$host/bin/$triple$android_api-clang"
      [ -x "$cc" ] || { echo "No encuentro $cc" >&2; exit 1; }
      cgo=1
      ;;
    ios)
      # rclone's C library (librclone), as a static library for YA! Box to link.
      command -v xcrun >/dev/null 2>&1 || { echo "Falta Xcode (el SDK de iPhone y iPad)." >&2; exit 1; }
      sdk=$(xcrun --sdk iphoneos --show-sdk-path)
      cc="$(xcrun --sdk iphoneos -f clang) -isysroot $sdk -arch arm64 -miphoneos-version-min=$ios_min"
      CGO_CFLAGS="-O2"
      CGO_LDFLAGS=""
      export CGO_CFLAGS CGO_LDFLAGS
      cgo=1
      mode="-buildmode=c-archive"
      pkg=./librclone
      ;;
  esac
  mkdir -p "$(dirname "$out")"
  echo "Motor de YA! Box (rclone $rclone_version) para $os/$arch${tags:+ con $tags}…"
  (
    cd "$here/rclone"
    env GOOS="$os" GOARCH="$arch" CGO_ENABLED="$cgo" CC="$cc" \
      go build -trimpath $mode ${tags:+-tags "$tags"} \
      -ldflags "-s -w -X github.com/rclone/rclone/fs.Version=$rclone_version-yabox$yabox_version" \
      -o "$out" "$pkg"
  )
}

case "$goos/$goarch" in
  darwin/universal)
    build_one darwin arm64 "$here/bin/darwin-arm64/yabox-engine"
    build_one darwin amd64 "$here/bin/darwin-amd64/yabox-engine"
    mkdir -p "$here/bin/darwin-universal"
    lipo -create -output "$here/bin/darwin-universal/yabox-engine" \
      "$here/bin/darwin-arm64/yabox-engine" "$here/bin/darwin-amd64/yabox-engine"
    echo "Listo: $here/bin/darwin-universal/yabox-engine"
    ;;
  android/*)
    case "$goarch" in
      arm64) abi=arm64-v8a ;;
      amd64) abi=x86_64 ;;
      *) echo "Android: arm64 o amd64" >&2; exit 1 ;;
    esac
    out="$here/bin/android/$abi/libyaboxengine.so"
    build_one android "$goarch" "$out"
    echo "Listo: $out"
    ;;
  ios/*)
    out="$here/bin/ios-arm64/libyaboxengine.a"
    build_one ios arm64 "$out"
    echo "Listo: $out"
    ;;
  *)
    out="$here/bin/$goos-$goarch/$(exe_name "$goos")"
    build_one "$goos" "$goarch" "$out"
    echo "Listo: $out"
    ;;
esac
