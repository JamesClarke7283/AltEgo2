# Shared Linux build tools. Source from the selected application workspace.
version=$(python3 -c 'import json; print(json.load(open("src-tauri/tauri.conf.json"))["version"])')
if [[ -n $release_tag && $release_tag != "v$version" ]]; then
    echo "Release tag must match v$version" >&2
    exit 1
fi
grep -Fx "version = \"$version\"" src-tauri/Cargo.toml

# Verify upstream binaries before running them. Use the static Trunk binary
# because the GNU build requires a newer glibc than Debian Bookworm provides.
download() {
    curl -fsSL --retry 4 "$2" -o "$tools/$1"
    echo "$3  $tools/$1" | sha256sum --check -
}
install_tool() {
    download "$1.tar.gz" "$2" "$3"
    tar -C "$tools" -xzf "$tools/$1.tar.gz" "$1"
}
install_tool cargo-tauri \
    https://github.com/tauri-apps/tauri/releases/download/tauri-cli-v2.13.1/cargo-tauri-x86_64-unknown-linux-gnu.tgz \
    a7ce5f42f83c7c6d943b64497969a36d496ca7a10f5be1c4e231e4c29684a245
install_tool trunk \
    https://github.com/trunk-rs/trunk/releases/download/v0.22.2/trunk-x86_64-unknown-linux-musl.tar.gz \
    4a90216d93c553f3d8b7401fce0dee588e0fb1eb1c6a379ebac81fabe820f25b
export PATH="$tools:$PATH"
