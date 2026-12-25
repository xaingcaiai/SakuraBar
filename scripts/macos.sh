#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
export MACOSX_DEPLOYMENT_TARGET=13.0
export CARGO_TARGET_DIR="$PWD/target"
app="$PWD/target/mac/SakuraBar.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp platform/macos/Info.plist "$app/Contents/"
cp assets/flowers/lit.png "$app/Contents/Resources/"
cargo test --locked --lib --test acceptance
parts=()
for a in ${ARCHS:-arm64 x86_64}; do
  triple="$a-apple-darwin"
  if [[ "$a" == arm64 ]]; then triple=aarch64-apple-darwin; fi
  rustup target add "$triple"
  cargo build --release --locked --lib --target "$triple"
  xcrun swiftc -swift-version 5 -O -target "$a-apple-macosx13.0" -framework ServiceManagement -framework QuartzCore -framework AppKit -framework Security -import-objc-header platform/macos/Engine.h platform/macos/main.swift "target/$triple/release/libsakurabar.a" -o "target/mac/sb-$a"
  parts+=("target/mac/sb-$a")
done
xcrun lipo -create "${parts[@]}" -output "$app/Contents/MacOS/SakuraBar"
codesign --force --sign "${SIGN_ID:--}" "$app"
codesign --verify --strict "$app"
hdiutil create -overwrite -format UDZO -volname SakuraBar -srcfolder "$app" "target/SakuraBar-$(cat VERSION).dmg"
