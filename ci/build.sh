#!/usr/bin/env bash
set -euo pipefail

version=$(python3 -c 'import json; print(json.load(open("src-tauri/tauri.conf.json"))["version"])')
if [[ -n ${CI_COMMIT_TAG:-} && $CI_COMMIT_TAG != "v$version" ]]; then
    echo "Release tag must match v$version" >&2
    exit 1
fi
grep -Fx "version = \"$version\"" src-tauri/Cargo.toml
rustup target add wasm32-unknown-unknown x86_64-pc-windows-gnu

# Verify upstream binaries before running them. Use the static Trunk binary
# because the GNU build requires a newer glibc than Debian Bookworm provides.
tools=$(mktemp -d)
trap 'rm -rf "$tools"' EXIT
install_tool() {
    curl --fail --silent --show-error --location --retry 4 "$2" -o "$tools/$1.tar.gz"
    echo "$3  $tools/$1.tar.gz" | sha256sum --check -
    tar -C "$tools" -xzf "$tools/$1.tar.gz" "$1"
}
install_tool cargo-tauri \
    https://github.com/tauri-apps/tauri/releases/download/tauri-cli-v2.13.1/cargo-tauri-x86_64-unknown-linux-gnu.tgz \
    a7ce5f42f83c7c6d943b64497969a36d496ca7a10f5be1c4e231e4c29684a245
install_tool trunk \
    https://github.com/trunk-rs/trunk/releases/download/v0.22.2/trunk-x86_64-unknown-linux-musl.tar.gz \
    4a90216d93c553f3d8b7401fce0dee588e0fb1eb1c6a379ebac81fabe820f25b
export PATH="$tools:$PATH"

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
