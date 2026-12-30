#!/usr/bin/env sh
# Builds MusiQ.app and packs it as .zip, .dmg and .pkg. macOS only.
# Usage: build-app.sh <x64|arm64>
# With MUSIQ_SIGN_IDENTITY="Developer ID Application: ..." the app is signed with
# that certificate; without it the signature is ad-hoc (required on Apple silicon).
set -eu
arch=${1:?usage: build-app.sh <x64|arm64>}
root=$(cd "$(dirname "$0")/../.." && pwd)
target=${CARGO_TARGET_DIR:-$root/target}
out=$target/package
app=$out/MusiQ.app

cd "$root"
cargo build --release -p musiq-app
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)

rm -rf "$out"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$target/release/musiq" "$app/Contents/MacOS/musiq"
cp LICENSE crates/musiq-app/fonts/OFL.txt "$app/Contents/Resources/"

iconset=$out/musiq.iconset
mkdir -p "$iconset"
for size in 16 32 128 256 512; do
    double=$((size * 2))
    sips -z "$size" "$size" packaging/icons/musiq-1024.png \
        --out "$iconset/icon_${size}x${size}.png" >/dev/null
    sips -z "$double" "$double" packaging/icons/musiq-1024.png \
        --out "$iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$iconset" -o "$app/Contents/Resources/musiq.icns"
rm -rf "$iconset"

sed "s/@VERSION@/$version/g" packaging/macos/Info.plist >"$app/Contents/Info.plist"

if [ -n "${MUSIQ_SIGN_IDENTITY:-}" ]; then
    codesign --force --options runtime --sign "$MUSIQ_SIGN_IDENTITY" "$app"
else
    codesign --force --deep --sign - "$app"
fi

ditto -c -k --keepParent "$app" "$out/MusiQ-macos-$arch.zip"

stage=$(mktemp -d)
cp -R "$app" "$stage/"
ln -s /Applications "$stage/Applications"
hdiutil create -volname MusiQ -srcfolder "$stage" -ov -format UDZO "$out/MusiQ-macos-$arch.dmg"

sh packaging/macos/pkg.sh "$version" "$app" "$out/MusiQ-macos-$arch.pkg"
ls -l "$out"
