#!/bin/bash
# The next build (asked for on 2026-12-29), written to build.txt and printed: «A20261229-2».
#   - the stage, from Cargo.toml's [package.metadata.yabox] stage: A Alfa, B Beta, R Release
#     Candidate, F the final version;
#   - the date it is built on this computer: year, month and day;
#   - after the dash, which build of that day: 1 for the first, one more for each after it.
# The About window shows it after the version, «Versión 1.0 (Build A20261229-2)». Run once for
# each build that is installed or handed out (packaging/macos/install-app.sh does). GitHub builds
# with build.txt as it is, so its installers carry the same build as the app installed here.
#
#   packaging/next-build.sh
set -euo pipefail
APP="$(cd "$(dirname "$0")/.." && pwd)"
STAGE="$(sed -n '/^\[package\.metadata\.yabox\]/,/^\[/ s/^stage = "\([ABRF]\)".*/\1/p' "$APP/Cargo.toml" | head -n 1)"
[ -n "$STAGE" ] || STAGE=A
TODAY="$(date +%Y%m%d)"
LAST=""
if [ -f "$APP/build.txt" ]; then LAST="$(tr -d '[:space:]' < "$APP/build.txt")"; fi
N=1
if [[ "$LAST" =~ ^[ABRF]([0-9]{8})-([0-9]+)$ ]] && [ "${BASH_REMATCH[1]}" = "$TODAY" ]; then
  N=$((BASH_REMATCH[2] + 1))
fi
echo "$STAGE$TODAY-$N" > "$APP/build.txt"
echo "$STAGE$TODAY-$N"
