#!/usr/bin/env bash
# Regenerate Urara Desktop icons for macOS, Windows, iOS, and Android from one logo.
# Usage: scripts/generate-icons.sh [source-jpeg]
set -euo pipefail

cd "$(dirname "$0")/.."

SOURCE="${1:-../Urara/docs/images/urara_logo.jpeg}"
SOURCES="src-tauri/icons/source"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

swiftc scripts/generate-icon-sources.swift -O -o "$TMP/generate-icon-sources"
"$TMP/generate-icon-sources" "$SOURCE" "$SOURCES"

pnpm tauri icon "$SOURCES/icon.json"

# Tauri builds icon.icns from the square default; replace it with the padded
# rounded macOS tile.
mkdir "$TMP/Urara.iconset"
while read -r size name; do
  sips -z "$size" "$size" "$SOURCES/macos-icon.png" --out "$TMP/Urara.iconset/$name" >/dev/null
done <<'EOF'
16 icon_16x16.png
32 icon_16x16@2x.png
32 icon_32x32.png
64 icon_32x32@2x.png
128 icon_128x128.png
256 icon_128x128@2x.png
256 icon_256x256.png
512 icon_256x256@2x.png
512 icon_512x512.png
1024 icon_512x512@2x.png
EOF
iconutil -c icns "$TMP/Urara.iconset" -o src-tauri/icons/icon.icns

# The App Store rejects iOS icons with an alpha channel.
for icon in src-tauri/icons/ios/*.png; do
  ffmpeg -loglevel error -y -i "$icon" -vf format=rgb24 "$TMP/ios.png"
  mv "$TMP/ios.png" "$icon"
done

# Keep only the desktop icons listed in tauri.conf.json plus the mobile sets.
rm -f src-tauri/icons/64x64.png src-tauri/icons/Square*.png src-tauri/icons/StoreLogo.png

# Monochrome menu-bar template icon for macOS (drawn from the Urara logo SVG).
TRAY_SOURCE="${2:-../Urara/docs/images/urara_logo_traced_monochrome.svg}"
swiftc scripts/render-tray-icon.swift -O -o "$TMP/render-tray-icon"
"$TMP/render-tray-icon" "$TRAY_SOURCE" src-tauri/icons/tray-template.png
