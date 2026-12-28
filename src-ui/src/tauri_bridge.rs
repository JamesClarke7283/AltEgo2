//! Thin async helpers that invoke our own Tauri commands.
//!
//! Using our own commands (rather than `tauri-wasm-rs`'s pre-release window
//! plugin bindings) keeps the IPC surface stable and visible in the
//! `src-tauri/src/lib.rs` invoke_handler list.

use gadgets_general::{RunOutput, RunRequest, SearchEngine, SettingsView};
use serde::{Deserialize, Serialize};
use tauri_wasm_rs::api::core::invoke;

#[derive(Serialize)]
struct Empty {}

async fn call_unit(cmd: &str) {
    let _ = invoke::<_, ()>(cmd, &Empty {}).await;
}

pub async fn minimize() {
    call_unit("minimize_window").await;
}

pub async fn toggle_maximize() {
    call_unit("toggle_maximize").await;
}

pub async fn close() {
    call_unit("close_window").await;
}

/// Fallback title-bar drag when `data-tauri-drag-region` misbehaves.
#[allow(dead_code)]
pub async fn start_dragging() {
    call_unit("start_dragging").await;
}

// ---------------------------------------------------------------------------
// Graph persistence
// ---------------------------------------------------------------------------

#[derive(Serialize)]
struct SaveGraphArgs {
    contents: String,
}

#[derive(Serialize)]
struct SaveGraphToArgs {
    path: String,
    contents: String,
}

/// Show the native save dialog and write `contents` to the chosen path.
/// Returns `Ok(Some(path))` when the user saved, `Ok(None)` when cancelled,
/// and `Err(msg)` on a genuine error (disk full, permission denied, ...).
pub async fn save_graph(contents: String) -> Result<Option<String>, String> {
    let res: Result<Option<String>, String> =
        match invoke::<_, Option<String>>("save_graph", &SaveGraphArgs { contents }).await {
            Ok(opt) => Ok(opt),
            Err(js) => Err(format!("{js:?}")),
        };
    res
}

/// Write `contents` directly to `path` without showing a dialog. Used once
/// the user has already named the file via "Save As".
pub async fn save_graph_to(path: String, contents: String) -> Result<(), String> {
    match invoke::<_, ()>("save_graph_to", &SaveGraphToArgs { path, contents }).await {
        Ok(()) => Ok(()),
        Err(js) => Err(format!("{js:?}")),
    }
}

#[derive(Deserialize)]
pub struct LoadedGraph {
    pub path: String,
    pub contents: String,
}

/// Show the native open dialog and read the chosen file.
pub async fn load_graph() -> Result<Option<LoadedGraph>, String> {
    match invoke::<_, Option<LoadedGraph>>("load_graph", &Empty {}).await {
        Ok(opt) => Ok(opt),
        Err(js) => Err(format!("{js:?}")),
    }
}

// ---------------------------------------------------------------------------
// Gadgets
// ---------------------------------------------------------------------------

#[derive(Serialize)]
struct GadgetCheckArgs {
    #[serde(rename = "runId")]
    run_id: String,
    username: String,
}

/// Kick off the Maigret username sweep. The backend emits
/// `gadget-progress::<run_id>` events while it runs, and this future
/// resolves with the final sorted `Vec<SiteCheckResult>` when the sweep
/// finishes (or an `Err(String)` on a hard failure such as malformed
/// site DB).
///
/// The caller is expected to subscribe to the progress event *before*
/// invoking, using `tauri_wasm_rs::api::event::listen`.
pub async fn gadget_check_username_streaming(
    run_id: String,
    username: String,
) -> Result<Vec<gadgets_maigret::SiteCheckResult>, String> {
    match invoke::<_, Vec<gadgets_maigret::SiteCheckResult>>(
        "gadget_check_username_streaming",
        &GadgetCheckArgs { run_id, username },
    )
    .await
    {
        Ok(v) => Ok(v),
        Err(e) => Err(error_text(e)),
    }
}

/// The message a command failed with. The bindings wrap a string in
/// `JsValue("…")`.
fn error_text(e: tauri_wasm_rs::Error) -> String {
    let tauri_wasm_rs::Error::Command(raw) = &e else {
        return e.to_string();
    };
    let Some(quoted) = raw.strip_prefix("JsValue(").and_then(|s| s.strip_suffix(')')) else {
        return raw.clone();
    };
    serde_json::from_str(quoted).unwrap_or_else(|_| quoted.trim_matches('"').to_string())
}

/// What a run fails with after [`gadget_cancel`].
pub const CANCELLED: &str = "Cancelled";

#[derive(Serialize)]
struct RunArgs<'a> {
    #[serde(rename = "runId")]
    run_id: &'a str,
    request: &'a RunRequest,
}

/// Run one gadget from `gadgets-general`.
pub async fn gadget_run(run_id: &str, request: &RunRequest) -> Result<RunOutput, String> {
    invoke("gadget_run", &RunArgs { run_id, request }).await.map_err(error_text)
}

#[derive(Serialize)]
struct CancelArgs {
    #[serde(rename = "runId")]
    run_id: String,
}

/// Stop a run of either kind. Its own future then fails with [`CANCELLED`].
pub async fn gadget_cancel(run_id: String) {
    let _ = invoke::<_, ()>("gadget_cancel", &CancelArgs { run_id }).await;
}

pub async fn gadget_settings() -> Result<SettingsView, String> {
    invoke("gadget_settings", &Empty {}).await.map_err(error_text)
}

#[derive(Serialize)]
struct SetKeyArgs {
    provider: &'static str,
    field: &'static str,
    value: String,
}

/// Save one credential. An empty `value` forgets it.
pub async fn gadget_set_key(provider: &'static str, field: &'static str, value: String) -> Result<SettingsView, String> {
    invoke("gadget_set_key", &SetKeyArgs { provider, field, value }).await.map_err(error_text)
}

#[derive(Serialize)]
struct SetOptionsArgs {
    #[serde(rename = "searchEngine")]
    search_engine: SearchEngine,
    limit: u32,
}

pub async fn gadget_set_options(search_engine: SearchEngine, limit: u32) -> Result<SettingsView, String> {
    invoke("gadget_set_options", &SetOptionsArgs { search_engine, limit }).await.map_err(error_text)
}

// ---------------------------------------------------------------------------
// MCP server
// ---------------------------------------------------------------------------

/// What connected apps may do besides reading the graph.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpAccess {
    pub edit: bool,
    pub gadgets: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpView {
    pub enabled: bool,
    pub running: bool,
    pub port: u16,
    pub token: String,
    pub access: McpAccess,
    pub error: Option<String>,
}

pub async fn mcp_status() -> Result<McpView, String> {
    invoke("mcp_status", &Empty {}).await.map_err(error_text)
}

#[derive(Serialize)]
struct McpConfigureArgs {
    enabled: bool,
    port: u16,
    access: McpAccess,
}

pub async fn mcp_configure(enabled: bool, port: u16, access: McpAccess) -> Result<McpView, String> {
    invoke("mcp_configure", &McpConfigureArgs { enabled, port, access }).await.map_err(error_text)
}

/// Replace the access token. Apps with the old one can no longer connect.
pub async fn mcp_new_token() -> Result<McpView, String> {
    invoke("mcp_new_token", &Empty {}).await.map_err(error_text)
}

#[derive(Serialize)]
struct McpReplyArgs {
    id: u64,
    /// JSON.
    value: Option<String>,
    error: Option<String>,
}

/// Answer an `mcp-request` event.
pub async fn mcp_reply(id: u64, answer: Result<String, String>) {
    let (value, error) = match answer {
        Ok(v) => (Some(v), None),
        Err(e) => (None, Some(e)),
    };
    if let Err(e) = invoke::<_, ()>("mcp_reply", &McpReplyArgs { id, value, error }).await {
        log::error!("[mcp] {}", error_text(e));
    }
}

#[derive(Serialize)]
struct OpenLinkArgs {
    url: String,
}

/// Open a web page in the user's browser.
pub async fn open_link(url: String) -> Result<(), String> {
    invoke("open_link", &OpenLinkArgs { url }).await.map_err(error_text)
}
