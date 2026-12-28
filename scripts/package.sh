#!/bin/sh
# Builds the release .so and puts the folder to copy into PengVIn's mods folder in dist/, with its ZIP
# and that ZIP's checksum beside it.
set -eu
cd "$(dirname "$0")/.."
cargo test --release
cargo build --release
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)
out=dist/VarIableWeather
zip=VarIableWeather-$version-pengvin.zip
rm -rf "$out" "dist/$zip" "dist/$zip.sha256"
mkdir -p "$out/docs"
cp target/release/libVarIableWeather.so VarIableWeather.ini README.md CHANGELOG.md "$out"
# The README's pictures: PengVIn shows them on the Mods page.
cp docs/readme-*.jpg "$out/docs"
sed "s/^version = .*/version = \"$version\"/" mod.toml >"$out/mod.toml"
cp LICENSE "$out/LICENSE.txt"
cp THIRD-PARTY.txt "$out"
sha256sum "$out/libVarIableWeather.so"
if command -v zip >/dev/null; then
    cd dist
    zip -qr "$zip" VarIableWeather
    sha256sum "$zip" | tee "$zip.sha256"
else
    echo "zip isn't installed: no $zip"
fi
