#!/usr/bin/env bash
# Monta o pacote .deb. Uso: packaging/linux/bundle-deb.sh <binário> <pasta de saída>
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -1)"
dir="$(mktemp -d)"
trap 'rm -rf "$dir"' EXIT

install -Dm755 "$1" "$dir/usr/bin/salamandra-app"
install -Dm644 "$root/packaging/linux/70-salamandra.rules" "$dir/usr/lib/udev/rules.d/70-salamandra.rules"
install -Dm644 "$root/app/desktop/icons/128x128.png" "$dir/usr/share/icons/hicolor/128x128/apps/salamandra.png"
mkdir -p "$dir/usr/share/applications" "$dir/DEBIAN" "$2"
cat > "$dir/usr/share/applications/salamandra.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Salamandra
Exec=salamandra-app
Icon=salamandra
Categories=Utility;
DESKTOP
cat > "$dir/DEBIAN/control" <<CONTROL
Package: salamandra
Version: $version
Architecture: amd64
Maintainer: polotto
Depends: zenity, libwebkit2gtk-4.1-0, libayatana-appindicator3-1, libxdo3, libudev1
Description: Open gaming mouse configurator
CONTROL
install -m755 "$root/packaging/linux/postinst.sh" "$dir/DEBIAN/postinst"
chmod 755 "$dir"
dpkg-deb --root-owner-group --build "$dir" "$2/salamandra_${version}_amd64.deb"
