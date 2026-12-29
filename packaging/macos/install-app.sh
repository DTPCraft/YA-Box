#!/bin/bash
# YA! Box installed on this Mac, in Applications (asked for on 2026-12-29: at the end of every
# round, in place of the one there). It counts the next build (packaging/next-build.sh), builds
# YA! Box for this Mac as while developing (Cargo.toml's profile.dev, which works as the
# installers' build), puts the app together with its engine (make-bundle.sh) and puts it in
# /Applications/YA! Box.app, file by file over the one there.
#
#   packaging/macos/install-app.sh               the next build, built and installed
#   packaging/macos/install-app.sh --same-build  the same build again (no new number)
#
# Each file is written beside the old one and then put in its place (rsync), so a YA! Box open
# from Applications goes on working; the next time it opens it is the new one.
set -euo pipefail
APP="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$APP"
if [ "${1:-}" != "--same-build" ]; then
  bash packaging/next-build.sh >/dev/null
fi
. packaging/version.sh
cargo build
# The engine for this Mac (built when it isn't there).
case "$(uname -m)" in
  arm64) ENGINE=engine/bin/darwin-arm64/yabox-engine ;;
  *) ENGINE=engine/bin/darwin-amd64/yabox-engine ;;
esac
if [ -x engine/bin/darwin-universal/yabox-engine ]; then ENGINE=engine/bin/darwin-universal/yabox-engine; fi
[ -x "$ENGINE" ] || bash engine/build-engine.sh

# Put together in a temporary folder (in Documents iCloud adds Finder information while it is
# signed, which codesign refuses).
STAGE="$(mktemp -d "${TMPDIR:-/tmp}/yabox-install.XXXXXX")"
trap 'rm -rf "$STAGE"' EXIT
# The program without the symbols only developers read (smaller).
cp target/debug/YABox "$STAGE/YABox"
strip -S -x "$STAGE/YABox" 2>/dev/null || true
bash packaging/macos/make-bundle.sh "$STAGE/YABox" "$ENGINE" "$STAGE" >/dev/null
NEW="$STAGE/YA! Box.app"

DEST="/Applications/YA! Box.app"
mkdir -p "$DEST"
rsync -a "$NEW/" "$DEST/"
# The Finder and the Dock see the new app (its icon, its version).
touch "$DEST"
# Files of an earlier YA! Box that this one doesn't have: named, so they can be removed.
extra="$(comm -23 <(cd "$DEST" && find . -type f | sort) <(cd "$NEW" && find . -type f | sort))"
if [ -n "$extra" ]; then
  echo "En $DEST quedan archivos de una versión anterior:"
  echo "$extra"
fi
if codesign --verify --strict "$DEST" 2>/dev/null; then
  echo "Instalada: $DEST, YA! Box $LABEL"
else
  echo "Instalada en $DEST (YA! Box $LABEL), pero su firma no se verifica: ver los archivos de arriba." >&2
  exit 1
fi
