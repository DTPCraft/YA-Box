# The version and the build, for the packaging scripts (sourced: `. packaging/version.sh` from the
# project's folder). With Cargo.toml's version 1.0.0 and build.txt's A20261229-1:
#   VERSION       1.0.0                      the package's (Info.plist, Debian, Inno Setup)
#   SHORT         1.0                        as people read it (no third number when it is 0)
#   BUILD         A20261229-1                the stage, the date and the day's build
#   LABEL         1.0 (Build A20261229-1)    as the About window shows it
#   TAG           1.0-A20261229-1            in the installers' names
#   APPLE_BUILD   20261229.1                 the Mac's and iPhone's build number (digits and dots)
#   DEB_VERSION   1.0.0~A20261229.1          Debian's, ordered: Alfa < Beta < Release Candidate < final
# Without build.txt the build is the stage with today's date and 1, as build.rs makes it.
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)"
case "$VERSION" in
  *.*.0) SHORT="${VERSION%.0}" ;;
  *) SHORT="$VERSION" ;;
esac
BUILD=""
if [ -f build.txt ]; then BUILD="$(tr -d '[:space:]' < build.txt)"; fi
if ! printf '%s' "$BUILD" | grep -Eq '^[ABRF][0-9]{8}-[0-9]+$'; then
  STAGE="$(sed -n '/^\[package\.metadata\.yabox\]/,/^\[/ s/^stage = "\([ABRF]\)".*/\1/p' Cargo.toml | head -n 1)"
  BUILD="${STAGE:-A}$(date -u +%Y%m%d)-1"
fi
LABEL="$SHORT (Build $BUILD)"
TAG="$SHORT-$BUILD"
APPLE_BUILD="$(printf '%s' "$BUILD" | cut -c2-9).${BUILD#*-}"
if [ "${BUILD%"${BUILD#?}"}" = F ]; then
  DEB_VERSION="$VERSION+$(printf '%s' "$BUILD" | tr '-' '.')"
else
  DEB_VERSION="$VERSION~$(printf '%s' "$BUILD" | tr '-' '.')"
fi
export VERSION SHORT BUILD LABEL TAG APPLE_BUILD DEB_VERSION
