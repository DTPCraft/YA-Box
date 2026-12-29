#!/bin/bash
# YA! Box for Linux (Debian, Ubuntu, Linux Mint, Pop!_OS, Raspberry Pi OS 64-bit…): one .deb for
# 64-bit PCs (amd64) and ARM computers (arm64). It carries both programs and both engines (rclone,
# from engine/rclone); when it's installed it keeps the pair the computer needs, removes the other
# and adds YA! Box to the applications menu: target/dist/YA-Box-<version>-<build>-Linux.deb, such
# as YA-Box-1.0-A20261229-1-Linux.deb (Debian's version: 1.0.0~A20261229.1). It depends on fuse3,
# which mounts the clouds as disks.
#
#   packaging/linux/build-deb.sh             builds everything first
#   packaging/linux/build-deb.sh --no-build  uses what is already built
#
# Runs on Debian or Ubuntu with Rust, Go 1.26 or later, dpkg-deb and the other processor's C
# linker (sudo apt install gcc-aarch64-linux-gnu, or gcc-x86-64-linux-gnu on an ARM computer).
# YA! Box links no system library beyond the C library (the window, graphics, file dialogs and
# clipboard libraries are opened at run time), so the other processor's half needs nothing else.
set -euo pipefail
APP="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$APP"
# The version and the build (build.txt): DEB_VERSION, TAG…
. packaging/version.sh
X64=target/x86_64-unknown-linux-gnu/release/YABox
ARM=target/aarch64-unknown-linux-gnu/release/YABox
EX64=engine/bin/linux-amd64/yabox-engine
EARM=engine/bin/linux-arm64/yabox-engine

if [ "${1:-}" != "--no-build" ]; then
  case "$(uname -m)" in
    aarch64 | arm64) HERE=aarch64-unknown-linux-gnu OTHER=x86_64-unknown-linux-gnu GNU=x86_64-linux-gnu ;;
    *) HERE=x86_64-unknown-linux-gnu OTHER=aarch64-unknown-linux-gnu GNU=aarch64-linux-gnu ;;
  esac
  rustup target add "$HERE" "$OTHER" >/dev/null 2>&1 || true
  cargo build --release --target "$HERE"
  LOW="$(printf %s "$OTHER" | tr - _)"
  UP="$(printf %s "$LOW" | tr '[:lower:]' '[:upper:]')"
  env "CARGO_TARGET_${UP}_LINKER=$GNU-gcc" "CC_$LOW=$GNU-gcc" "AR_$LOW=$GNU-ar" cargo build --release --target "$OTHER"
  bash engine/build-engine.sh linux amd64
  bash engine/build-engine.sh linux arm64
fi
for b in "$X64" "$ARM" "$EX64" "$EARM"; do
  [ -x "$b" ] || { echo "Falta $b: compílalo primero (sin --no-build)." >&2; exit 1; }
done

# The newest system library (glibc) either program asks for: the package asks for at least that.
glibc_of() { readelf -V "$1" | grep -o 'GLIBC_[0-9.]*' | sed 's/GLIBC_//' | sort -uV | tail -n 1; }
GLIBC="$(printf '%s\n%s\n' "$(glibc_of "$X64")" "$(glibc_of "$ARM")" | sort -V | tail -n 1)"

WORK="$APP/target/dist/linux"
ROOT="$WORK/yabox"
rm -rf "$WORK"
mkdir -p "$ROOT/DEBIAN" "$ROOT/usr/lib/yabox/amd64" "$ROOT/usr/lib/yabox/arm64" "$ROOT/usr/share/applications" "$ROOT/usr/share/doc/yabox"
# Each program with its engine beside it, where YA! Box looks for it.
install -m 755 "$X64" "$ROOT/usr/lib/yabox/amd64/YABox"
install -m 755 "$EX64" "$ROOT/usr/lib/yabox/amd64/yabox-engine"
install -m 755 "$ARM" "$ROOT/usr/lib/yabox/arm64/YABox"
install -m 755 "$EARM" "$ROOT/usr/lib/yabox/arm64/yabox-engine"
install -m 644 packaging/linux/yabox.desktop "$ROOT/usr/share/applications/yabox.desktop"
# The icon at every size of the file managers' and menus' views (src/icons.rs, LINUX_SIZES), and
# the drawing itself, scalable, for any other.
for n in 16 22 24 32 48 64 96 128 256 512 1024; do
  mkdir -p "$ROOT/usr/share/icons/hicolor/${n}x${n}/apps"
  install -m 644 "assets/icons-app/yabox-$n.png" "$ROOT/usr/share/icons/hicolor/${n}x${n}/apps/yabox.png"
done
mkdir -p "$ROOT/usr/share/icons/hicolor/scalable/apps"
install -m 644 assets/icons-app/yabox.svg "$ROOT/usr/share/icons/hicolor/scalable/apps/yabox.svg"
{
  echo "YA! Box"
  echo
  echo "Motor: rclone (https://rclone.org), licencia MIT:"
  echo
  cat engine/rclone/COPYING
  echo
  echo "Iconos: Lucide (https://lucide.dev), licencia ISC:"
  echo
  cat assets/icons/LICENSE-lucide.txt
} > "$ROOT/usr/share/doc/yabox/copyright"

SIZE_KB="$(du -sk "$ROOT/usr" | cut -f1)"
cat > "$ROOT/DEBIAN/control" <<CONTROL
Package: yabox
Version: $DEB_VERSION
Section: utils
Priority: optional
Architecture: all
Installed-Size: $((SIZE_KB / 2))
Depends: libc6 (>= $GLIBC), libgcc-s1, fuse3
Recommends: libvulkan1, mesa-vulkan-drivers, libegl1, libxkbcommon-x11-0, xdg-desktop-portal
Maintainer: YA! Box <packaging@yabox.invalid>
Description: Tus nubes como discos de este equipo
 YA! Box monta Google Drive, OneDrive, Box, Dropbox y muchas más nubes como
 discos, compara y sincroniza carpetas en dos vías, busca duplicados, renombra
 en masa e indexa su contenido. Este paquete sirve para equipos amd64 y arm64:
 al instalarse conserva solo los programas del procesador del equipo.
CONTROL

cat > "$ROOT/DEBIAN/preinst" <<'PREINST'
#!/bin/sh
set -e
case "$(dpkg --print-architecture)" in
  amd64 | arm64) ;;
  *)
    echo "YA! Box funciona en equipos amd64 (Intel y AMD de 64 bits) y arm64; este es $(dpkg --print-architecture)." >&2
    exit 1
    ;;
esac
exit 0
PREINST

# After unpacking: keep this computer's programs, link YA! Box as «yabox», refresh the menu and
# the icons.
cat > "$ROOT/DEBIAN/postinst" <<'POSTINST'
#!/bin/sh
set -e
if [ "$1" = configure ]; then
  ARCH="$(dpkg --print-architecture)"
  ln -sf "/usr/lib/yabox/$ARCH/YABox" /usr/bin/yabox
  for other in amd64 arm64; do
    [ "$other" = "$ARCH" ] || rm -f "/usr/lib/yabox/$other/YABox" "/usr/lib/yabox/$other/yabox-engine"
  done
  if command -v update-desktop-database >/dev/null 2>&1; then update-desktop-database -q /usr/share/applications || true; fi
  if command -v gtk-update-icon-cache >/dev/null 2>&1; then gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor || true; fi
fi
exit 0
POSTINST

cat > "$ROOT/DEBIAN/postrm" <<'POSTRM'
#!/bin/sh
set -e
case "$1" in
  remove | purge)
    rm -f /usr/bin/yabox
    rmdir /usr/lib/yabox/amd64 /usr/lib/yabox/arm64 /usr/lib/yabox 2>/dev/null || true
    if command -v update-desktop-database >/dev/null 2>&1; then update-desktop-database -q /usr/share/applications || true; fi
    ;;
esac
exit 0
POSTRM
chmod 755 "$ROOT/DEBIAN/preinst" "$ROOT/DEBIAN/postinst" "$ROOT/DEBIAN/postrm"

DEB="$APP/target/dist/YA-Box-$TAG-Linux.deb"
rm -f "$DEB"
dpkg-deb --build --root-owner-group "$ROOT" "$DEB" >/dev/null
echo "Listo: $DEB ($(du -h "$DEB" | cut -f1)); pide glibc $GLIBC o posterior."
