#!/bin/bash
set -eu
export MACOSX_DEPLOYMENT_TARGET=12.0
for t in x86_64-apple-darwin aarch64-apple-darwin; do
 rustup target add "$t"
 cargo build --release --locked --target "$t"
done
app="Vesper VPS.app/Contents"
mkdir -p "$app/MacOS" "$app/Resources"
lipo -create target/{x86_64,aarch64}-apple-darwin/release/vesper-desktop -output "$app/MacOS/vesper-desktop"
cp LICENSE assets/*-LICENSE "$app/Resources/"
cat > "$app/Info.plist" <<'PLIST'
<plist version="1.0"><dict><key>CFBundleIdentifier</key><string>io.vesper.vps.desktop</string><key>CFBundleName</key><string>Vesper VPS</string><key>CFBundleExecutable</key><string>vesper-desktop</string><key>CFBundlePackageType</key><string>APPL</string><key>CFBundleVersion</key><string>1</string><key>CFBundleShortVersionString</key><string>0.2.0</string></dict></plist>
PLIST
codesign --force --sign - "Vesper VPS.app"
hdiutil create -ov -volname "Vesper VPS" -srcfolder "Vesper VPS.app" Vesper.dmg
