//! The username sweep, and the registry it sits in.
//!
//! Every other gadget comes from the `gadgets-general` catalogue and runs
//! through `crate::lookup`. The sweep has its own path because its results
//! stream in over a minute or so.
//!
//! A gadget is a named action that, given a node, can enrich the graph
//! (fetch data, add child nodes, run OSINT sweeps, …). Each `GadgetDef`
//! advertises which `EntityType`s it applies to; the right-click context
//! menu uses `gadgets_for(entity)` to decide what to offer.
//!
//! Gadgets are plain `const` data with a function pointer, so they're
//! `Copy + 'static` and safe to stash in Leptos signal contexts.

use leptos::prelude::*;
use wasm_bindgen_futures::spawn_local;

use gadgets_maigret::{ProgressBatch, StatusCounts};
use indexmap::IndexMap;

use crate::lookup;
use crate::state::{AppState, EntityType, GadgetRun, Node};
use crate::tauri_bridge;

/// Static description of a gadget — what it's called, who it applies to,
/// and the function that kicks it off.
pub struct GadgetDef {
    /// Stable ID (used for logging / future persistence; not user-visible).
    pub id: &'static str,
    /// Short label shown in the context menu.
    pub label: &'static str,
    /// Tooltip / one-line description.
    pub description: &'static str,
    /// Entity types this gadget is applicable to, subtypes included.
    pub applies_to: &'static [&'static str],
    /// Entry point — gets a snapshot of app state + the target node.
    pub run: fn(AppState, &Node),
}

pub const GADGETS: &[GadgetDef] = &[GadgetDef {
    id: "maigret_check_username",
    label: "Check Username",
    description: "Look for this username on about 3,000 websites (Maigret).",
    applies_to: &["Alias", "Affiliation"],
    run: run_check_username,
}];

/// Which gadgets apply to this entity type? Returned in declaration order.
pub fn gadgets_for(entity: EntityType) -> Vec<&'static GadgetDef> {
    GADGETS
        .iter()
        .filter(|g| g.applies_to.iter().any(|kind| gadgets_general::is_a(&entity.name(), kind)))
        .collect()
}

// ---------------------------------------------------------------------------
// Gadget implementations
// ---------------------------------------------------------------------------

/// Launch the Maigret username sweep for an alias or a profile.
///
/// Flow:
///   1. Read the username; bail with an alert if empty.
///   2. Seed a fresh `GadgetRun` in AppState and focus the panel on it.
///   3. Subscribe to `gadget-progress::<run_id>`; patch the run as events
///      arrive (this is what produces the live feed).
///   4. Invoke `gadget_check_username_streaming`; when it resolves, stash
///      the final `Vec<SiteCheckResult>` into the run and mark it done.
fn run_check_username(state: AppState, node: &Node) {
    // ---- 1. extract the username ----
    // Profiles carry it in `Username`, aliases in their name.
    let username = node
        .properties
        .get("Username")
        .map(|v| v.trim())
        .filter(|v| !v.is_empty())
        .or_else(|| (node.entity_type == EntityType::Alias).then(|| node.primary_value()))
        .unwrap_or_default()
        .trim_start_matches('@')
        .to_string();
    log::info!(
        "[gadget] run_check_username invoked (username={:?}, node_id={:?})",
        username,
        node.id
    );
    if username.is_empty() {
        log::warn!("[gadget] aborting: no username");
        if let Some(w) = web_sys::window() {
            let _ = w.alert_with_message(
                "This node has no username yet. Fill it in and try again.",
            );
        }
        return;
    }

    // Asked again while the same sweep is still going: show that one rather
    // than starting a second.
    let title = format!("Check Username: {username}");
    let running = state.gadget_runs.with_untracked(|runs| {
        runs.values()
            .find(|r| r.source_node_id == node.id && r.title == title && !r.finished.get_untracked())
            .map(|r| r.run_id.clone())
    });
    if running.is_some() {
        state.active_gadget_run.set(running);
        return;
    }

    // ---- 2. seed state ----
    let run_id = generate_run_id();
    let run_id_for_state = run_id.clone();
    let source_node_id = node.id;
    let new_run = state.keep(|| GadgetRun {
        run_id: run_id_for_state.clone(),
        title: title.clone(),
        source_node_id,
        completed: RwSignal::new(0),
        total: RwSignal::new(0),
        results: RwSignal::new(Vec::new()),
        counts: RwSignal::new(StatusCounts::default()),
        spawned_nodes: RwSignal::new(IndexMap::new()),
        finished: RwSignal::new(false),
        error: RwSignal::new(None),
    });
    state.gadget_runs.update(|runs: &mut IndexMap<String, GadgetRun>| {
        runs.insert(run_id_for_state, new_run);
    });
    state.active_gadget_run.set(Some(run_id.clone()));
    lookup::show_loading(state, &run_id, &title, "Maigret");
    log::info!("[gadget] GadgetRun seeded, panel should now be visible (run_id={run_id})");

    // ---- 3. subscribe BEFORE invoking ----
    //
    // The backend starts emitting `gadget-progress::<run_id>` events as
    // soon as the runner's first Progress lands on its mpsc channel —
    // which can happen within a few ms after invoke reaches the backend.
    // If we started both concurrently (`join!`), a fast backend could
    // beat our listener subscription and we'd miss the first batch
    // (which carries the `total` count, so the progress bar would stay
    // at 0 until the final-Vec sync on completion — no live feed).
    //
    // Fix: `listen().await` FIRST, so the subscription is live at the
    // webview layer, THEN spawn the invoke + pump concurrently.
    let event_name = format!("gadget-progress::{run_id}");
    let run_id_for_invoke = run_id.clone();
    let run_id_for_pump = run_id.clone();

    spawn_local(async move {
        // Grab the RwSignal handles for this run. They're Copy (integer
        // IDs) so we can move them freely into each inner task.
        let Some(run) = state
            .gadget_runs
            .with_untracked(|m| m.get(&run_id_for_pump).cloned())
        else {
            log::error!("[gadget] lost our own run in gadget_runs map; aborting");
            return;
        };

        // Subscribe FIRST — completes when the webview has confirmed the
        // listener. Any events emitted after this point are buffered in
        // the stream until we start polling.
        log::info!("[gadget] subscribing to event stream: {event_name}");
        let stream = match tauri_wasm_rs::api::event::listen::<ProgressBatch>(&event_name).await {
            Ok(s) => {
                log::info!("[gadget] listener registered");
                Some(s)
            }
            Err(e) => {
                log::warn!(
                    "[gadget] listener failed ({e:?}); proceeding with final-result sync only"
                );
                None
            }
        };

        // Now that the subscription is live, pump and invoke can run
        // concurrently without racing.
        let pump = async {
            let Some(mut stream) = stream else { return futures::future::pending().await };
            use futures::StreamExt;
            let mut batches_seen = 0usize;
            while let Some(ev) = stream.next().await {
                let batch = ev.payload;
                batches_seen += 1;
                if batches_seen == 1 || batches_seen % 20 == 0 {
                    log::debug!(
                        "[gadget] batch #{} (completed={}/{}, +{} results)",
                        batches_seen,
                        batch.completed,
                        batch.total,
                        batch.new_results.len()
                    );
                }
                // One reactive update per batch (typically 10–50
                // results), not one per site. This is the main perf win:
                // 3 000 events → ~60 update cycles.
                run.completed.set(batch.completed);
                run.total.set(batch.total);
                if !batch.new_results.is_empty() {
                    run.counts.update(|c| {
                        for r in &batch.new_results {
                            c.bump(&r.status);
                        }
                    });
                    run.results.update(|v| v.extend(batch.new_results));
                    // From here on the panel shows what is going on.
                    lookup::hide_loading(state, &run_id_for_pump);
                }
            }
            log::info!("[gadget] event stream ended after {batches_seen} batches");
        };

        let invoke = async {
            log::info!("[gadget] invoking backend command");
            match tauri_bridge::gadget_check_username_streaming(
                run_id_for_invoke.clone(),
                username,
            )
            .await
            {
                Ok(final_results) => {
                    log::info!(
                        "[gadget] backend returned {} results",
                        final_results.len()
                    );
                    // Recompute counts from scratch on the final list so
                    // we can't drift from dropped events.
                    let mut counts = StatusCounts::default();
                    for r in &final_results {
                        counts.bump(&r.status);
                    }
                    let len = final_results.len();
                    run.results.set(final_results);
                    run.counts.set(counts);
                    run.completed.set(len);
                    run.total.update(|t| {
                        if *t < len {
                            *t = len;
                        }
                    });
                    run.finished.set(true);
                }
                Err(e) => {
                    log::error!("[gadget] backend error: {e}");
                    // Cancelled halfway: keep what was found.
                    if e != tauri_bridge::CANCELLED || run.results.with_untracked(|r| r.is_empty()) {
                        run.error.set(Some(e));
                    }
                    run.finished.set(true);
                }
            }
        };

        // The event stream never ends by itself. Dropping it when the sweep
        // is over is what unsubscribes the listener.
        futures::pin_mut!(pump, invoke);
        futures::future::select(pump, invoke).await;
        lookup::hide_loading(state, &run_id_for_pump);
        log::info!("[gadget] run {run_id_for_pump} fully drained");
    });
}

/// Cheap process-local unique id. We don't need cryptographic uniqueness;
/// just something the backend can route progress events to and that's
/// distinct between concurrent runs.
pub fn generate_run_id() -> String {
    let ms = js_sys::Date::now() as u64;
    let rand = (js_sys::Math::random() * 1_000_000_000.0) as u64;
    format!("run-{ms}-{rand}")
}

/// Build a favicon URL for a given site URL.
///
/// Uses Google's public `s2/favicons` service, which:
///   * works for any public site without CORS fuss (browsers treat it as
///     an `<img>` source, not an API call);
///   * falls back to a sensible placeholder when the site doesn't serve a
///     favicon at a discoverable location;
///   * normalises size — we always get a 64 × 64 PNG.
///
/// Returns `None` if we can't extract a host from the input URL (unlikely;
/// Maigret URLs always look like `https://host/{username}`).
pub fn favicon_url(site_url: &str) -> Option<String> {
    let host = host_of(site_url)?;
    Some(format!(
        "https://www.google.com/s2/favicons?domain={host}&sz=64"
    ))
}

/// Extract the host component from a URL without pulling in the `url`
/// crate (which isn't in the frontend dep graph). Handles `http://` and
/// `https://` prefixes; everything else returns `None`.
fn host_of(url: &str) -> Option<&str> {
    let after_scheme = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let end = after_scheme
        .find(|c: char| c == '/' || c == ':' || c == '?' || c == '#')
        .unwrap_or(after_scheme.len());
    let host = &after_scheme[..end];
    if host.is_empty() {
        None
    } else {
        Some(host)
    }
}
