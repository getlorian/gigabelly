#!/bin/sh
# Builds the macOS widget for both processors. `tauri build` runs this and puts the result
# into the app. Needs the Xcode command line tools.
# APPLE_SIGNING_IDENTITY: as in release-mac.sh. Without it, the widget is signed ad hoc.
set -eu
cd "$(dirname "$0")/.."
source=src-tauri/widget
out=target/widget
bundle=$out/GigaBellyWidget.appex
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
rm -rf "$out"
mkdir -p "$bundle/Contents/MacOS" "$bundle/Contents/Resources"

for arch in arm64 x86_64; do
  # Extensions start in the system's own main function, which then finds `@main`.
  xcrun swiftc -O -swift-version 5 -parse-as-library -application-extension -module-name GigaBellyWidget \
    -target "$arch-apple-macosx12.0" -Xlinker -e -Xlinker _NSExtensionMain \
    -o "$out/$arch" "$source/DiskView.swift" "$source/DiskWidget.swift" &
  eval "$arch=\$!"
done
wait "$arm64"
wait "$x86_64"
lipo -create -output "$bundle/Contents/MacOS/GigaBellyWidget" "$out/arm64" "$out/x86_64"

cp "$source/Info.plist" "$bundle/Contents/"
plutil -replace CFBundleShortVersionString -string "$version" "$bundle/Contents/Info.plist"
plutil -replace CFBundleVersion -string "$version" "$bundle/Contents/Info.plist"
cp -R "$source"/belly-*.png "$source"/*.lproj "$bundle/Contents/Resources/"

identity=${APPLE_SIGNING_IDENTITY:--}
# Notarization requires a timestamp, which an ad hoc signature cannot have.
[ "$identity" = - ] && stamp=--timestamp=none || stamp=--timestamp
codesign --force --options runtime "$stamp" --entitlements "$source/entitlements.plist" -s "$identity" "$bundle"
