#!/usr/bin/env sh
# Builds an AppImage locally. Needs cargo, gcc, pkg-config, libasound2-dev,
# libdbus-1-dev and curl; no root. Release builds are made by release.yml.
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
target=${CARGO_TARGET_DIR:-$root/target}
arch=$(uname -m)
tools=$target/tools
out=$target/package
appdir=$target/MusiQ.AppDir

cd "$root"
cargo build --release -p musiq-app
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)

mkdir -p "$tools" "$out"
tool=$tools/linuxdeploy-$arch.AppImage
if [ ! -x "$tool" ]; then
    curl -fsSL -o "$tool.part" \
        "https://github.com/linuxdeploy/linuxdeploy/releases/download/continuous/linuxdeploy-$arch.AppImage"
    chmod +x "$tool.part"
    mv "$tool.part" "$tool"
fi

rm -rf "$appdir"
# Works on systems without FUSE (WSL, CI).
export APPIMAGE_EXTRACT_AND_RUN=1
# The old `strip` bundled with linuxdeploy does not understand libraries from
# newer distributions.
export NO_STRIP=1
LDAI_OUTPUT="$out/MusiQ-$version-$arch.AppImage" "$tool" \
    --appdir "$appdir" \
    --executable "$target/release/musiq" \
    --desktop-file "$root/packaging/linux/musiq.desktop" \
    --icon-file "$root/packaging/icons/musiq.png" \
    --output appimage
ls -l "$out"
