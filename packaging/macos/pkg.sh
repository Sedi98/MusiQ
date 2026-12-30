#!/usr/bin/env sh
# Usage: pkg.sh <version> <MusiQ.app> <out.pkg>
# Installer with two choices: the app (always) and the `musiq` terminal command.
set -eu
version=$1
app=$2
out=$3
work=$(mktemp -d)
mkdir -p "$work/app-root" "$work/cli-root/usr/local/bin"
cp -R "$app" "$work/app-root/MusiQ.app"
install -m 755 packaging/macos/musiq-cli "$work/cli-root/usr/local/bin/musiq"
pkgbuild --root "$work/app-root" --install-location /Applications \
    --identifier app.musiq.player.app --version "$version" "$work/app.pkg"
pkgbuild --root "$work/cli-root" \
    --identifier app.musiq.player.cli --version "$version" "$work/cli.pkg"
sed "s/@VERSION@/$version/g" packaging/macos/distribution.xml >"$work/distribution.xml"
productbuild --distribution "$work/distribution.xml" --package-path "$work" "$out"
