#!/bin/sh
# Builds, signs and notarizes the Mac packages: the app as .dmg, the same app as .app.tar.gz
# for updates, and the belly command as .zip.
# APPLE_SIGNING_IDENTITY: name or hash of a Developer ID Application certificate.
# NOTARY_PROFILE: profile saved with `xcrun notarytool store-credentials`, by default "gigabelly".
set -eu
cd "$(dirname "$0")/.."
: "${APPLE_SIGNING_IDENTITY:?is not set}"
export APPLE_SIGNING_IDENTITY
profile=${NOTARY_PROFILE:-gigabelly}
# An app without the key could never be updated.
! grep -q '"pubkey": ""' src-tauri/tauri.conf.json || { echo "plugins.updater.pubkey in tauri.conf.json is empty"; exit 1; }
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
target=target/universal-apple-darwin/release
out=target/release-mac/$version
rm -rf "$out"
mkdir -p "$out"

CI=true npx tauri build --target universal-apple-darwin --bundles app,dmg
cp "$target/bundle/dmg/GigaBelly_${version}_universal.dmg" "$out/"

cargo build --release -p gigabelly-cli --target aarch64-apple-darwin --target x86_64-apple-darwin
lipo -create -output "$out/belly" target/aarch64-apple-darwin/release/belly target/x86_64-apple-darwin/release/belly
codesign --force --options runtime --timestamp -s "$APPLE_SIGNING_IDENTITY" "$out/belly"
zip -jqX "$out/belly_${version}_macos.zip" "$out/belly" LICENSE THIRD_PARTY_LICENSES.txt

notarize() {
  xcrun notarytool submit "$1" --keychain-profile "$profile" --wait --timeout 30m >"$1.log" 2>&1
  grep -q 'status: Accepted' "$1.log" || { cat "$1.log"; return 1; }
  rm "$1.log"
}
notarize "$out/belly_${version}_macos.zip" & zip=$!
notarize "$out/GigaBelly_${version}_universal.dmg"
wait "$zip"
# A single executable cannot carry a ticket. macOS looks it up online.
xcrun stapler staple "$out/GigaBelly_${version}_universal.dmg"
rm "$out/belly"
# Approved together with the disk image that contains it.
xcrun stapler staple "$target/bundle/macos/GigaBelly.app"
COPYFILE_DISABLE=1 tar -czf "$out/GigaBelly_${version}_universal.app.tar.gz" -C "$target/bundle/macos" GigaBelly.app
(cd "$out" && shasum -a 256 *.dmg *.zip *.tar.gz | tee SHA256SUMS)
