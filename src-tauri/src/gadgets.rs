//! Commands behind the general gadgets: running and cancelling them, and the
//! settings they use.
//!
//! API keys live in `gadgets.json` in the app's config folder, readable only
//! by the user. They never travel back to the webview, which gets a
//! `SettingsView` (which keys exist, not what they are).

use std::collections::HashMap;
use std::future::Future;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use gadgets_general::{MAX_LIMIT, RunOutput, RunRequest, SearchEngine, Settings, SettingsView};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_opener::OpenerExt;
use tokio::sync::oneshot;

/// What a cancelled run fails with. The frontend compares against it.
const CANCELLED: &str = "Cancelled";

pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

// ------------------------------------------------------------------ runs

/// Runs in progress, so they can be cancelled.
#[derive(Default)]
pub struct Runs(Mutex<HashMap<String, oneshot::Sender<()>>>);

impl Runs {
    /// Wait for `work`, unless [`Runs::cancel`] is called for `id` first.
    /// Cancelling drops the work, which closes its connections.
    pub async fn cancellable<T>(&self, id: &str, work: impl Future<Output = Result<T, String>>) -> Result<T, String> {
        let (tx, rx) = oneshot::channel();
        lock(&self.0).insert(id.to_string(), tx);
        let out = tokio::select! {
            out = work => out,
            _ = rx => Err(CANCELLED.into()),
        };
        lock(&self.0).remove(id);
        out
    }

    fn cancel(&self, id: &str) {
        if let Some(tx) = lock(&self.0).remove(id) {
            let _ = tx.send(());
        }
    }
}

#[tauri::command]
pub async fn gadget_run(
    runs: State<'_, Runs>,
    store: State<'_, Store>,
    run_id: String,
    request: RunRequest,
) -> Result<RunOutput, String> {
    let settings = store.settings()?;
    runs.cancellable(&run_id, gadgets_general::run(&request, &settings)).await
}

#[tauri::command]
pub fn gadget_cancel(runs: State<'_, Runs>, run_id: String) {
    runs.cancel(&run_id);
}

// -------------------------------------------------------------- settings

/// The saved settings. An unreadable file is an error rather than an empty
/// set of keys, so that saving cannot wipe it.
pub struct Store {
    path: PathBuf,
    settings: Mutex<Result<Settings, String>>,
}

impl Store {
    pub fn open(app: &AppHandle) -> Self {
        match app.path().app_config_dir() {
            Ok(dir) => Self::at(dir.join("gadgets.json")),
            Err(e) => Store { path: PathBuf::new(), settings: Mutex::new(Err(format!("No settings folder: {e}"))) },
        }
    }

    fn at(path: PathBuf) -> Self {
        let settings = match std::fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|_| format!("{} is damaged. Fix or remove it, then restart AltEgo.", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Settings::default()),
            Err(e) => Err(format!("Could not read {}: {e}", path.display())),
        };
        Store { path, settings: Mutex::new(settings) }
    }

    pub fn settings(&self) -> Result<Settings, String> {
        lock(&self.settings).clone()
    }

    /// Change the settings and save them. A failed save changes nothing.
    fn update(&self, change: impl FnOnce(&mut Settings)) -> Result<SettingsView, String> {
        let mut guard = lock(&self.settings);
        let mut next = guard.clone()?;
        change(&mut next);
        let json = serde_json::to_vec_pretty(&next).map_err(|e| e.to_string())?;
        write_private(&self.path, &json).map_err(|e| format!("Could not save the settings: {e}"))?;
        let view = next.view();
        *guard = Ok(next);
        Ok(view)
    }
}

/// Replace `path` in one step with a file only this user can read.
pub fn write_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    // A leftover from a crash could have other permissions.
    let _ = std::fs::remove_file(&tmp);
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(&tmp)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(&tmp, path)
}

#[tauri::command]
pub fn gadget_settings(store: State<'_, Store>) -> Result<SettingsView, String> {
    store.settings().map(|s| s.view())
}

/// Save one credential, or forget it if `value` is empty.
#[tauri::command]
pub fn gadget_set_key(
    store: State<'_, Store>,
    provider: String,
    field: String,
    value: String,
) -> Result<SettingsView, String> {
    let known = gadgets_general::providers()
        .iter()
        .any(|p| p.id == provider && p.keys.iter().any(|k| k.id == field));
    if !known {
        return Err("Unknown setting".into());
    }
    let value = value.trim().to_string();
    store.update(|s| {
        let key = format!("{provider}.{field}");
        if value.is_empty() {
            s.keys.remove(&key);
        } else {
            s.keys.insert(key, value);
        }
    })
}

#[tauri::command]
pub fn gadget_set_options(
    store: State<'_, Store>,
    search_engine: SearchEngine,
    limit: u32,
) -> Result<SettingsView, String> {
    store.update(|s| {
        s.search_engine = search_engine;
        s.limit = limit.clamp(1, MAX_LIMIT);
    })
}

/// Open a web page in the user's browser. Results come from strangers, so
/// nothing but http and https gets through.
#[tauri::command]
pub fn open_link(app: AppHandle, url: String) -> Result<(), String> {
    if !is_web_link(&url) {
        return Err("Only web links can be opened".into());
    }
    app.opener().open_url(url, None::<&str>).map_err(|e| e.to_string())
}

fn is_web_link(url: &str) -> bool {
    tauri::Url::parse(url).is_ok_and(|u| matches!(u.scheme(), "http" | "https") && u.has_host())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("altego-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn keys_survive_a_restart_and_are_private() {
        let dir = temp("keys");
        let path = dir.join("gadgets.json");
        let view = Store::at(path.clone())
            .update(|s| {
                s.keys.insert("shodan.api_key".into(), "abc".into());
            })
            .unwrap();
        assert_eq!(view.saved, ["shodan.api_key"]);
        let again = Store::at(path.clone());
        assert_eq!(again.settings().unwrap().key("shodan", "api_key"), Some("abc"));
        // Also when the file is replaced.
        again.update(|s| s.limit = 7).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_damaged_file_is_not_overwritten() {
        let dir = temp("damaged");
        let path = dir.join("gadgets.json");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&path, "{\"keys\": {").unwrap();
        let store = Store::at(path.clone());
        assert!(store.settings().is_err() && store.update(|s| s.limit = 1).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "{\"keys\": {");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn only_web_links_open() {
        assert!(is_web_link("https://example.com/a?b=c"));
        for bad in ["file:///etc/passwd", "javascript:alert(1)", "mailto:a@example.com", "/bin/sh", ""] {
            assert!(!is_web_link(bad), "{bad}");
        }
    }

    /// The commands accept what the frontend sends and answer in its types.
    #[test]
    fn commands_speak_the_frontends_language() {
        use tauri::test::{INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder, mock_context, noop_assets};
        let dir = temp("ipc");
        let app = mock_builder()
            .manage(Runs::default())
            .manage(Store::at(dir.join("gadgets.json")))
            .invoke_handler(tauri::generate_handler![gadget_run, gadget_cancel, gadget_settings, gadget_set_key, gadget_set_options])
            .build(mock_context(noop_assets()))
            .unwrap();
        let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default()).build().unwrap();
        fn call(window: &tauri::WebviewWindow<MockRuntime>, cmd: &str, args: serde_json::Value) -> Result<serde_json::Value, serde_json::Value> {
            let request = tauri::webview::InvokeRequest {
                cmd: cmd.into(),
                callback: tauri::ipc::CallbackFn(0),
                error: tauri::ipc::CallbackFn(1),
                url: if cfg!(windows) { "http://tauri.localhost" } else { "tauri://localhost" }.parse().unwrap(),
                body: args.into(),
                headers: Default::default(),
                invoke_key: INVOKE_KEY.to_string(),
            };
            get_ipc_response(window, request).map(|b| b.deserialize().unwrap())
        }
        use serde_json::json;
        let key = json!({"provider": "shodan", "field": "api_key", "value": " topsecret "});
        let view = call(&window, "gadget_set_key", key).unwrap();
        assert_eq!(view["saved"], json!(["shodan.api_key"]));
        assert!(call(&window, "gadget_set_key", json!({"provider": "nope", "field": "x", "value": "y"})).is_err());
        let options = json!({"searchEngine": SearchEngine::Brave, "limit": 9999});
        let view = call(&window, "gadget_set_options", options).unwrap();
        assert_eq!(view["limit"], json!(MAX_LIMIT));
        assert_eq!(serde_json::from_value::<SettingsView>(view).unwrap().search_engine, SearchEngine::Brave);
        assert!(!call(&window, "gadget_settings", json!({})).unwrap().to_string().contains("topsecret"));

        // Runs on this machine alone, without a network.
        let request = json!({
            "gadget": "text/text-matching-a-pattern/Phrase", "entity": "Phrase",
            "value": "call 555 now", "properties": {"Pattern": "[0-9]+"},
        });
        let out = call(&window, "gadget_run", json!({"runId": "r1", "request": request})).unwrap();
        assert_eq!(serde_json::from_value::<RunOutput>(out).unwrap().results[0].value, "555");
        call(&window, "gadget_cancel", json!({"runId": "r1"})).unwrap();
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn a_run_can_be_cancelled() {
        let runs = Runs::default();
        let endless = runs.cancellable("a", std::future::pending::<Result<(), String>>());
        let stop = async {
            tokio::task::yield_now().await;
            runs.cancel("a");
        };
        let (out, ()) = tokio::join!(endless, stop);
        assert_eq!(out, Err(CANCELLED.into()));
        assert_eq!(runs.cancellable("a", async { Ok(1) }).await, Ok(1));
        assert!(lock(&runs.0).is_empty());
    }
}
