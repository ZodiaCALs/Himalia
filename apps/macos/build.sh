#!/usr/bin/env bash
set -euo pipefail
VERSION="${VERSION:-0.0.1}"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
DIST="${ROOT}/dist"
mkdir -p "${DIST}"
cd "${ROOT}/apps/macos"
swift build -c release
APP="${DIST}/Himalia.app"
rm -rf "${APP}"
mkdir -p "${APP}/Contents/MacOS" "${APP}/Contents/Resources"
cp ".build/release/HimaliaApp" "${APP}/Contents/MacOS/HimaliaApp"
cat > "${APP}/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>Himalia</string>
  <key>CFBundleIdentifier</key><string>com.zodiacals.himalia</string>
  <key>CFBundleShortVersionString</key><string>${VERSION}</string>
  <key>CFBundleExecutable</key><string>HimaliaApp</string>
  <key>CFBundlePackageType</key><string>APPL</string>
</dict></plist>
EOF
hdiutil create -volname "Himalia ${VERSION}" -srcfolder "${APP}" -ov -format UDZO "${DIST}/Himalia-${VERSION}-macOS.dmg"
