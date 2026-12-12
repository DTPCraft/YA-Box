#!/bin/sh
# YA! Box's engine: rclone, built from its own source in engine/rclone (copied from
# https://github.com/rclone/rclone, version in engine/rclone/VERSION, MIT licence in
# engine/rclone/COPYING). YA! Box starts it in the background and talks to it on this computer
# only (its remote control, with a password made at each start).
#
#   engine/build-engine.sh                    # for this computer
#   engine/build-engine.sh linux arm64        # for another system and processor
#   engine/build-engine.sh darwin universal   # macOS: Apple Silicon and Intel in one program
#
# The program lands in engine/bin/<system>-<processor>/yabox-engine (yabox-engine.exe on
# Windows): YA! Box looks for it there while developing, and the installer scripts take it from
# there. Needs Go 1.26 or later (https://go.dev/dl/); a copy in .tools/go is used when there is one.
#
# How each system mounts the clouds as disks:
# - Windows: WinFsp (the installer offers it), through rclone's cmount; no C compiler needed.
# - macOS: the Mac's own NFS client (nfsmount), with nothing to install; and macFUSE or FUSE-T when
#   they are installed (cmount, which needs cgo and the FUSE headers at build time: set
#   FUSE_INCLUDE to their folder if they aren't in /usr/local/include/fuse).
# - Linux: FUSE (the fuse3 package), pure Go.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
if [ -x "$root/.tools/go/bin/go" ]; then
  PATH="$root/.tools/go/bin:$PATH"
  GOPATH="$root/.tools/gopath"
  GOCACHE="$root/.tools/gocache"
  export PATH GOPATH GOCACHE
fi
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

exe_name() {
  if [ "$1" = windows ]; then echo yabox-engine.exe; else echo yabox-engine; fi
}

build_one() {
  os=$1
  arch=$2
  out=$3
  tags=""
  cgo=0
  cc=${CC:-cc}
  case "$os" in
    windows) tags="cmount" ;;
    darwin)
      inc=""
      for d in "${FUSE_INCLUDE:-}" /usr/local/include/fuse /usr/local/include/osxfuse/fuse; do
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
        cc="clang -arch $a -mmacosx-version-min=11.0"
        CGO_CFLAGS="-I$inc -O2"
        export CGO_CFLAGS
      else
        echo "Sin las cabeceras de macFUSE/FUSE-T: el motor montará con el NFS del Mac (nfsmount)." >&2
      fi
      ;;
  esac
  mkdir -p "$(dirname "$out")"
  echo "Motor de YA! Box (rclone $rclone_version) para $os/$arch${tags:+ con $tags}…"
  (
    cd "$here/rclone"
    env GOOS="$os" GOARCH="$arch" CGO_ENABLED="$cgo" CC="$cc" \
      go build -trimpath ${tags:+-tags "$tags"} \
      -ldflags "-s -w -X github.com/rclone/rclone/fs.Version=$rclone_version-yabox$yabox_version" \
      -o "$out" .
  )
}

if [ "$goos" = darwin ] && [ "$goarch" = universal ]; then
  build_one darwin arm64 "$here/bin/darwin-arm64/yabox-engine"
  build_one darwin amd64 "$here/bin/darwin-amd64/yabox-engine"
  mkdir -p "$here/bin/darwin-universal"
  lipo -create -output "$here/bin/darwin-universal/yabox-engine" \
    "$here/bin/darwin-arm64/yabox-engine" "$here/bin/darwin-amd64/yabox-engine"
  echo "Listo: $here/bin/darwin-universal/yabox-engine"
else
  out="$here/bin/$goos-$goarch/$(exe_name "$goos")"
  build_one "$goos" "$goarch" "$out"
  echo "Listo: $out"
fi
