#!/bin/bash
# Tries YA! Box's .deb as a person would (run as root, on Debian or Ubuntu): installs it with apt
# (which brings fuse3), checks that it kept the programs of this computer's processor, that YA! Box
# starts and that its engine runs (--selftest), then removes it and checks nothing is left.
#
#   sudo packaging/linux/check-deb.sh [target/dist/YA-Box-<version>-<build>-Linux.deb]
set -euo pipefail
APP="$(cd "$(dirname "$0")/../.." && pwd)"
DEB="${1:-$(ls -t "$APP"/target/dist/YA-Box-*-Linux.deb | head -n 1)}"
ok=1
check() { if eval "$2"; then echo "✓ $1"; else echo "✗ $1"; ok=0; fi; }
export DEBIAN_FRONTEND=noninteractive
apt-get install -y -qq "$DEB" >/dev/null
ARCH="$(dpkg --print-architecture)"
OTHER=arm64
[ "$ARCH" = arm64 ] && OTHER=amd64
check "instalado (yabox $(dpkg-query -W -f='${Version}' yabox))" "dpkg -s yabox >/dev/null 2>&1"
check "YA! Box y su motor de $ARCH están" "[ -x /usr/lib/yabox/$ARCH/YABox ] && [ -x /usr/lib/yabox/$ARCH/yabox-engine ]"
check "los de $OTHER se quitaron" "[ ! -e /usr/lib/yabox/$OTHER/YABox ] && [ ! -e /usr/lib/yabox/$OTHER/yabox-engine ]"
check "la orden yabox existe" "[ -x /usr/bin/yabox ]"
check "fuse3 está instalado" "dpkg -s fuse3 >/dev/null 2>&1"
check "$(yabox --version 2>/dev/null) arranca" "yabox --version 2>/dev/null | grep -q '^YA! Box '"
HOME_TEST="$(mktemp -d)"
check "el motor arranca y responde" "YABOX_HOME='$HOME_TEST' yabox --selftest >/dev/null 2>&1"
rm -rf "$HOME_TEST"
check "aparece en el menú de aplicaciones" "[ -f /usr/share/applications/yabox.desktop ]"
apt-get remove -y -qq yabox >/dev/null
check "se quita sin dejar nada" "[ ! -e /usr/bin/yabox ] && [ ! -d /usr/lib/yabox ]"
if [ "$ok" = 1 ]; then echo "Todo bien."; else echo "Hay problemas."; exit 1; fi
