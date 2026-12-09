#!/usr/bin/env bash
# Monta o Salamandra.app a partir do binário compilado.
# Uso: packaging/macos/bundle.sh <binário> <pasta de saída>
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
binary="$1"
app="$2/Salamandra.app"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -1)"

rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$binary" "$app/Contents/MacOS/salamandra-app"
cp "$root/app/desktop/icons/icon.icns" "$app/Contents/Resources/"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>Salamandra</string>
  <key>CFBundleDisplayName</key><string>Salamandra</string>
  <key>CFBundleIdentifier</key><string>com.polotto.salamandra</string>
  <key>CFBundleExecutable</key><string>salamandra-app</string>
  <key>CFBundleIconFile</key><string>icon.icns</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
# Sem certificado, a assinatura é "ad hoc" e o requisito padrão é o hash do binário (cdhash):
# muda a cada build e o macOS esquece a permissão de Acessibilidade. Fixar o requisito pelo
# identificador do app faz o sistema reconhecer o app entre builds.
codesign --force --sign - -r='designated => identifier "com.polotto.salamandra"' "$app"
# Falha se o requisito fixo não foi gravado: sem ele a permissão de Acessibilidade se perde a cada build.
codesign -d -r- "$app" 2>&1 | grep -q 'identifier "com.polotto.salamandra"' \
  || { echo "assinatura sem o requisito fixo" >&2; exit 1; }
echo "$app"
