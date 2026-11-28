#!/usr/bin/env bash
# Builds dist/Yakamoz.app and dist/yakamoz-<version>-macos-<arch>.dmg.
#
#   scripts/package-macos.sh            # this Mac's architecture
#   scripts/package-macos.sh universal  # Apple Silicon + Intel (needs both rustup targets)
#
# The app is ad-hoc signed only (not notarized): see "Install" in the README.
set -euo pipefail
cd "$(dirname "$0")/.."

mode="${1:-native}"
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
app=dist/Yakamoz.app
rm -rf dist/Yakamoz.app dist/dmg
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"

if [[ "$mode" == "universal" ]]; then
  cargo build --locked --release --target aarch64-apple-darwin
  cargo build --locked --release --target x86_64-apple-darwin
  lipo -create -output "$app/Contents/MacOS/yakamoz" \
    target/aarch64-apple-darwin/release/yakamoz \
    target/x86_64-apple-darwin/release/yakamoz
  arch=universal
else
  cargo build --locked --release
  cp target/release/yakamoz "$app/Contents/MacOS/yakamoz"
  arch=$(uname -m)
fi

sed "s/__VERSION__/${version}/g" packaging/macos/Info.plist > "$app/Contents/Info.plist"
cp assets/icons/yakamoz.icns "$app/Contents/Resources/yakamoz.icns"
codesign --force --deep --sign - "$app"

# Disk image: the app plus an /Applications shortcut to drag it onto.
mkdir -p dist/dmg
cp -R "$app" dist/dmg/
ln -s /Applications dist/dmg/Applications
dmg="dist/yakamoz-${version}-macos-${arch}.dmg"
rm -f "$dmg"
hdiutil create -quiet -volname "Yakamoz ${version}" -srcfolder dist/dmg -ov -format UDZO "$dmg"
rm -rf dist/dmg

echo "built $app"
echo "built $dmg"
