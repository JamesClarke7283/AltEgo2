#!/usr/bin/env bash
# Cross-compile and package the Apple silicon desktop app on Linux.
set -euo pipefail

tools=$(mktemp -d)
trap 'rm -rf "$tools"' EXIT
ci="$PWD/ci"
out="$PWD/dist"
release_tag=${CI_COMMIT_TAG:-}

# A branch pipeline can build an older tag without changing its source or
# publishing anything. Tag pipelines always use their own checkout.
if [[ -z $release_tag && -n ${MACOS_SOURCE_TAG:-} ]]; then
    release_tag=$MACOS_SOURCE_TAG
    [[ $release_tag =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]]
    mkdir "$tools/source"
    git rev-parse "refs/tags/$release_tag^{commit}"
    git archive "refs/tags/$release_tag" | tar -x -C "$tools/source"
    cd "$tools/source"
fi
source "$ci/tools.sh"

target=aarch64-apple-darwin
rustup target add wasm32-unknown-unknown "$target"
download sdk.tar.xz \
    https://github.com/joseluisq/macosx-sdks/releases/download/15.5/MacOSX15.5.sdk.tar.xz \
    c15cf0f3f17d714d1aa5a642da8e118db53d79429eb015771ba816aa7c6c1cbd
tar -C "$tools" -xJf "$tools/sdk.tar.xz"
export SDKROOT="$tools/MacOSX15.5.sdk"
export MACOSX_DEPLOYMENT_TARGET=11.0
export CC_aarch64_apple_darwin=clang AR_aarch64_apple_darwin=llvm-ar
export CFLAGS_aarch64_apple_darwin="-isysroot $SDKROOT"
cat > "$tools/arm64-link" <<'LINK'
#!/bin/sh
exec clang --target=arm64-apple-macos"$MACOSX_DEPLOYMENT_TARGET" -fuse-ld=lld -isysroot "$SDKROOT" "$@"
LINK
chmod +x "$tools/arm64-link"
export CARGO_TARGET_AARCH64_APPLE_DARWIN_LINKER="$tools/arm64-link"
cargo tauri build --ci --target "$target" --no-bundle \
    --config '{"bundle":{"macOS":{"minimumSystemVersion":"11.0"}}}' -- --locked

# Tauri's native app and DMG bundlers require a macOS host.
download signing.tar.gz \
    https://github.com/indygreg/apple-platform-rs/releases/download/apple-codesign%2F0.29.0/apple-codesign-0.29.0-x86_64-unknown-linux-musl.tar.gz \
    dbe85cedd8ee4217b64e9a0e4c2aef92ab8bcaaa41f20bde99781ff02e600002
tar -C "$tools" -xzf "$tools/signing.tar.gz" --strip-components=1 --wildcards '*/rcodesign'
install_tool zapp \
    https://github.com/Ironpark/zapp/releases/download/v1.7.1/zapp_Linux_x86_64.tar.gz \
    7ddd2945ed0ad6ac7822796a516daa3df8b4b76fdfa3dc1ad17d7f610796d7ef

product=$(python3 -c 'import json; print(json.load(open("src-tauri/tauri.conf.json"))["productName"])')
app="$tools/$product.app"
contents="$app/Contents"
binary="$contents/MacOS/src_tauri"
install -Dm755 "target/$target/release/src_tauri" "$binary"
install -Dm644 src-tauri/icons/icon.icns "$contents/Resources/icon.icns"
python3 - "$contents/Info.plist" <<'PY'
import json, os, plistlib, sys

with open("src-tauri/tauri.conf.json") as source:
    config = json.load(source)
with open(sys.argv[1], "wb") as plist:
    plistlib.dump({
        "CFBundleDisplayName": config["productName"],
        "CFBundleName": config["productName"],
        "CFBundleIdentifier": config["identifier"],
        "CFBundleShortVersionString": config["version"],
        "CFBundleVersion": config["version"],
        "CFBundleExecutable": "src_tauri",
        "CFBundleIconFile": "icon.icns",
        "CFBundlePackageType": "APPL",
        "CFBundleInfoDictionaryVersion": "6.0",
        "LSMinimumSystemVersion": os.environ["MACOSX_DEPLOYMENT_TARGET"],
        "LSApplicationCategoryType": "public.app-category.developer-tools",
        "NSHighResolutionCapable": True,
    }, plist)
PY

# An ad hoc signature seals the executable and resources without a Developer ID.
rcodesign sign "$app"
# Check the signed page hashes directly. Ad hoc signatures have no CMS certificate.
rcodesign extract code-directory "$binary" > "$tools/directory"
grep -Fw ADHOC "$tools/directory"
sed -En 's/^ +([0-9a-f]{64}),$/\1/p' "$tools/directory" > "$tools/pages"
rcodesign compute-code-hashes "$binary" | cmp - "$tools/pages"
grep -F "Info (1): $(sha256sum "$contents/Info.plist" | cut -d' ' -f1)" "$tools/directory"
grep -F "Resources (3): $(sha256sum "$contents/_CodeSignature/CodeResources" | cut -d' ' -f1)" "$tools/directory"
file "$binary" | grep -F "Mach-O 64-bit arm64 executable"
mkdir -p "$out"
base="AltEgo2-$version-macos-arm64"
tar -czf "$out/$base.app.tar.gz" -C "$tools" "$product.app"
zapp dmg --no-config --no-sign --no-notarize --app "$app" --title "$product" --out "$out/$base.dmg"
7z t "$out/$base.dmg"
7z x -so "$out/$base.dmg" "$product/$product.app/Contents/MacOS/src_tauri" | cmp - "$binary"
(cd "$out" && sha256sum "$base.app.tar.gz" "$base.dmg" > SHA256SUMS-macos && cat SHA256SUMS-macos)
