#!/usr/bin/env bash
set -euo pipefail

tools=$(mktemp -d)
trap 'rm -rf "$tools"' EXIT
release_tag=${CI_COMMIT_TAG:-}
source ci/tools.sh
rustup target add wasm32-unknown-unknown x86_64-pc-windows-gnu

# Bookworm's NSIS 3.08 lacks the Restart Manager definitions used by Tauri.
# Add the 3.13 header in a private copy of the compiler's resource directory.
export NSISDIR="$tools/nsis"
cp -r /usr/share/nsis "$NSISDIR"
header="$NSISDIR/Include/Win/RestartManager.nsh"
curl -fsSL --retry 4 https://raw.githubusercontent.com/kichik/nsis/v313/Include/Win/RestartManager.nsh -o "$header"
echo "67149978412da9b283e2e1abe48a360093df9caf6363373e2cabe463978b7c0e  $header" | sha256sum --check -

cargo fetch --locked
cargo test --locked -p xtask

mkdir -p dist
base="AltEgo2-$version"
target=x86_64-pc-windows-gnu
cargo tauri build --ci --target "$target" --bundles nsis -- --locked
installer="dist/$base-windows-x64-setup.exe"
cp target/"$target"/release/bundle/nsis/*-setup.exe "$installer"
7z l "$installer" > "$tools/contents"
grep -F 'Type = Nsis' "$tools/contents"
grep -Fi 'WebView2Loader.dll' "$tools/contents"
7z x -y "-o$tools/payload" "$installer" src_tauri.exe
file "$tools/payload/src_tauri.exe" | grep -E 'PE32\+.*x86-64'

cargo tauri build --ci --bundles deb,rpm,appimage -- --locked
cp target/release/bundle/deb/*.deb "dist/$base-linux-amd64.deb"
cp target/release/bundle/rpm/*.rpm "dist/$base-linux-x86_64.rpm"
cp target/release/bundle/appimage/*.AppImage "dist/$base-linux-x86_64.AppImage"
(cd dist && sha256sum AltEgo2-* > SHA256SUMS && cat SHA256SUMS)
