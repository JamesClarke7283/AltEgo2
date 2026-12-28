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

## Gadgets

A gadget looks something up about a node and offers the results as new nodes.
Right-click a node to see the gadgets for its type, or search the menu by name.
Gadgets that need a key show a lock until you add one.

- **Keys:** click the cog in the title bar. Each service has a link to where you
  get a key. Keys are saved unencrypted in `gadgets.json` in the app's config
  folder, readable only by your user account on Linux and macOS. They are sent
  only to the service they belong to.
- **Web search:** DuckDuckGo is the default and needs no key. Brave Search needs
  an API key. DuckDuckGo limits how often you can search.
- **Maltego transforms:** AltEgo can run transforms from any server that uses
  Maltego's open protocol, such as a `maltego-trx` project started with
  `python project.py runserver`. Add its address under Transform server in
  Settings, then choose "Run a transform by name" on a node.
- **Technologies:** the Wappalyzer gadget opens a website and lists what it is
  built with. It reads the page without running it, so a few technologies that
  only show in a browser are missed. The fingerprints in `gadgets-general/data`
  come from [webappanalyzer](https://github.com/enthec/webappanalyzer) (GPL-3.0).
- **What leaves your machine:** running a gadget sends the node's value to that
  service. Some gadgets contact the investigated site itself.

Gadgets live in `gadgets-general`, one file per theme in `src/catalog`. The
username sweep is in `gadgets-maigret`. To add a gadget, add a row to its
provider; `src/model.rs` explains the syntax. To try gadgets without the app:

```sh
cargo run -p gadgets-general --example gadget -- list
cargo run -p gadgets-general --example gadget -- run ID ENTITY VALUE
```

## MCP server

AltEgo can be an MCP server, so that AI apps on your computer can read the open
graph, change it and run gadgets. Click the cog, open the **MCP server** tab and
turn on "Allow apps to connect". The tab has the setup text for Claude Code and
for apps that use an `mcpServers` file.

The server is off by default. It listens on `127.0.0.1` only, and every request
needs the access token from the tab. You can keep apps from changing the graph
or running gadgets. They never see your API keys, but what they read goes to
the AI service they use. The code is in `src-tauri/src/mcp.rs` (server and
tools) and `src-ui/src/mcp.rs` (the graph).

## Desktop builds

```sh
cargo tauri build
```

Tauri runs `cargo xtask before-build` to build the frontend with Trunk in
release mode. Use `cargo tauri build --debug` for a debug build of both the
frontend and the desktop app. Mobile builds are disabled locally and in CI.

## Releases

Download [GitLab releases](https://git.novora.ai/novora/AltEgo2/-/releases)
for Windows x64 (NSIS setup.exe), Linux x86_64 (DEB, RPM and AppImage), and
macOS on Apple silicon (DMG and compressed .app). The Windows installer is
unsigned. The Mac app has an ad hoc signature and no Apple notarization, so
macOS may block it on first launch.

For a local build on an Apple silicon Mac, install the prerequisites above and run
`cargo tauri build --target aarch64-apple-darwin --bundles app,dmg`.

To publish, set the same version in `src-ui/Cargo.toml`,
`src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json`, refresh `Cargo.lock`, add
a section for the version to `CHANGELOG.md` (publishing fails without one),
commit the changes and push a matching tag such as `v0.1.0`. GitLab builds all platforms on the untagged
Linux Docker runner. MinGW cross-compiles the Windows executable and NSIS
packages it. CI extracts the installer to check the payload before uploading.
The Apple silicon job uses Clang, LLD and the macOS 15.5 SDK to cross-compile
the app. It signs the bundle with rcodesign, creates the DMG with Zapp and
checks the packaged executable. CI downloads a checksum-pinned SDK from
[macosx-sdks](https://github.com/joseluisq/macosx-sdks). The SDK is excluded
from release files. The release links to all six downloads and a combined
SHA256SUMS in the package registry.

Run a branch pipeline manually to test the build without publishing.
Set `MACOS_SOURCE_TAG` in a branch pipeline to build only the Apple silicon
packages from an existing release tag. The job uses the branch's build scripts
and the tag's source. GitLab keeps build artifacts for seven days. Published
downloads remain available in the package registry.
