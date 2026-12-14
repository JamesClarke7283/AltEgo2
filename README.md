![AltEgo 2](./Altego2.png)

# AltEgo 2

AltEgo 2 is a desktop investigation tool for exploring relationships on a graph.

## Prerequisites

Install [Rust with rustup](https://rustup.rs/) and the
[Tauri desktop prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS.
The workspace selects stable Rust and the `wasm32-unknown-unknown` target for the
Leptos 0.9.0-rc2 frontend. The frontend requires Rust 1.88 or newer.

Install the same build tools used in CI and make sure Cargo's bin directory is on your `PATH`.

```sh
cargo install --locked tauri-cli --version '=2.13.1'
cargo install --locked trunk --version '=0.22.2'
```

Trunk compiles Tailwind CSS v4 from `src-ui/input.css` and SCSS from
`src-ui/public/scss/main.scss`. It can download the standalone tools if needed.
Node.js and npm are unnecessary. For the optional VS Code formatter, run
`cargo install --locked leptosfmt`.

## Development

Run the desktop app with live frontend updates from the repository root.

```sh
cargo tauri dev
```

## Desktop builds

```sh
cargo tauri build
```

Tauri runs `cargo xtask before-build` to build the frontend with Trunk in
release mode. Use `cargo tauri build --debug` for a debug build of both the
frontend and the desktop app. Mobile builds are disabled locally and in CI.

## Releases

Download [GitLab releases](https://git.novora.ai/novora/AltEgo2/-/releases)
for Windows x64 (NSIS setup.exe) and Linux x86_64 (DEB, RPM and AppImage).
The Windows installer is unsigned.

To publish, set the same version in `src-tauri/Cargo.toml` and
`src-tauri/tauri.conf.json`, refresh `Cargo.lock`, commit the changes and push
a matching tag such as `v0.1.0`. GitLab builds both platforms on the untagged
Linux Docker runner. MinGW cross-compiles the Windows executable and NSIS
packages it. CI extracts the installer to check the payload before uploading.
The release links to the verified files and SHA256SUMS in the package registry.

Run a branch pipeline manually for a build without publishing. Job artifacts
keep the EXE, DEB and RPM for seven days. The AppImage is available on tagged
releases because it can exceed the instance's job artifact size limit.
