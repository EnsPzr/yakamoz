#!/usr/bin/env bash
# Regenerates every app icon from the drawing in src/logo.rs:
#   assets/icons/yakamoz-<size>.png   (Linux, README, general use)
#   assets/icons/yakamoz.ico          (embedded in the Windows .exe by build.rs)
#   assets/icons/yakamoz.icns         (macOS .app bundle; needs macOS `iconutil`)
#   assets/icons/tray-template-*.png  (reference renders of the menu bar icon)
# Run it after changing the logo and commit the results.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo run --quiet --features preview -- --export-icons assets/icons

if command -v iconutil >/dev/null; then
  iconutil --convert icns --output assets/icons/yakamoz.icns assets/icons/yakamoz.iconset
else
  echo "iconutil not found (macOS only): yakamoz.icns was not regenerated" >&2
fi
rm -rf assets/icons/yakamoz.iconset
ls -l assets/icons
