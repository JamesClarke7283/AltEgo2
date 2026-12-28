//! Bottom-right panel with the results of a gadget run. Click a result to
//! add it to the graph, click again to take it back.

use gadgets_general::{Found, MATCH, SELF};
use leptos::prelude::*;
use wasm_bindgen_futures::spawn_local;

use crate::components::icons::{EntityIcon, IconCheck, IconExternalLink, IconSpinner};
use crate::lookup;
use crate::state::{AppState, EntityType, LookupRun};
use crate::tauri_bridge;

#[component]
pub fn GadgetResults() -> impl IntoView {
    let state = AppState::expect();
    // Which run to show. The loading screen comes first.
    let shown = Memo::new(move |_| {
        let id = state.active_gadget_run.get()?;
        let covered = state.loading.with(|l| l.as_ref().is_some_and(|l| l.run_id == id));
        (!covered && state.lookup_runs.with(|m| m.contains_key(&id))).then_some(id)
    });
    move || {
        let id = shown.get()?;
        let run = state.lookup_runs.with_untracked(|m| m.get(&id).cloned())?;
        Some(view! { <Panel run=run /> })
    }
}

#[component]
fn Panel(run: LookupRun) -> impl IntoView {
    let state = AppState::expect();
    let run = StoredValue::new(run);
    let with = move || run.get_value();
    let (output, added, finished, error) = run.with_value(|r| (r.output, r.added, r.finished, r.error));
    let source = run.with_value(|r| r.source_node_id);
    let on_node = state.nodes.with_untracked(|m| m.get(&source).map(|n| n.primary_value().to_string())).unwrap_or_default();

    let count = move || output.with(|o| o.results.len());
    let status = move || match (finished.get(), count()) {
        (true, _) if error.with(|e| e.is_some()) => String::new(),
        (false, _) => "Running…".to_string(),
        (true, 1) => "1 result".to_string(),
        (true, n) => format!("{n} results"),
    };
    let in_graph = move || {
        state.nodes.with(|nodes| added.with(|m| m.values().filter(|a| nodes.contains_key(&a.node)).count()))
    };

    view! {
        <div
            class="fixed bottom-4 right-4 flex flex-col rounded-md shadow-2xl \
                   bg-white dark:bg-zinc-900 \
                   border border-zinc-200 dark:border-zinc-700 \
                   text-sm text-zinc-700 dark:text-zinc-200"
            style="width: 420px; max-height: 70vh; z-index: 999;"
            data-results="true"
        >
            <div class="flex items-center gap-2 px-3 py-2 border-b border-zinc-200 dark:border-zinc-700">
                <div class="min-w-0 flex-1">
                    <div class="font-medium truncate">{run.with_value(|r| r.title.clone())}</div>
                    <div class="text-xs truncate text-zinc-500 dark:text-zinc-400">
                        {run.with_value(|r| r.provider)} " · " {on_node}
                    </div>
                </div>
                <span class="text-xs shrink-0 text-zinc-500 dark:text-zinc-400">{status}</span>
                <button
                    class="text-zinc-500 hover:text-zinc-900 dark:hover:text-white rounded px-1 leading-none"
                    title="Close"
                    on:click=move |_| state.active_gadget_run.set(None)
                >"×"</button>
            </div>

            <Show when=move || { count() > 0 } fallback=|| ()>
                <div class="flex items-center gap-2 px-3 py-2 text-xs \
                            border-b border-zinc-200 dark:border-zinc-700">
                    <button
                        class="px-2 py-1 rounded bg-orange-500 text-white hover:bg-orange-600"
                        on:click=move |_| lookup::add_all(state, &with())
                    >"Add all"</button>
                    <span class="text-zinc-500 dark:text-zinc-400">
                        {move || match in_graph() {
                            0 => "or click a result to add it".to_string(),
                            n => format!("{n} in the graph"),
                        }}
                    </span>
                </div>
            </Show>

            <div class="flex-1 overflow-y-auto" style="overscroll-behavior: contain;">
                {move || {
                    if let Some(e) = error.get() {
                        view! { <Failure message=e provider=run.with_value(|r| r.provider) /> }.into_any()
                    } else if !finished.get() {
                        view! {
                            <div class="p-3 flex items-center gap-2 text-zinc-500 dark:text-zinc-400">
                                <IconSpinner class="w-4 h-4 animate-spin".to_string() />
                                <span class="flex-1">"Still running"</span>
                                <button
                                    class="text-xs rounded px-1.5 py-0.5 hover:bg-zinc-200 dark:hover:bg-zinc-800"
                                    on:click=move |_| lookup::cancel(state, run.with_value(|r| r.run_id.clone()))
                                >"Cancel"</button>
                            </div>
                        }.into_any()
                    } else if count() == 0 {
                        view! {
                            <div class="p-3 italic text-zinc-500 dark:text-zinc-400">"Nothing found."</div>
                        }.into_any()
                    } else {
                        view! {
                            <ul class="divide-y divide-zinc-200 dark:divide-zinc-800">
                                {output.with(|o| o.results.iter().enumerate().map(|(i, f)| view! {
                                    <Row run=run index=i found=f.clone() />
                                }).collect_view())}
                            </ul>
                            {output.with(|o| o.truncated).then(|| view! {
                                <div class="px-3 py-2 text-xs text-zinc-500 dark:text-zinc-400">
                                    "There are more. Raise the result limit in Settings to see them."
                                </div>
                            })}
                        }.into_any()
                    }
                }}
            </div>
        </div>
    }
}

#[component]
fn Failure(message: String, provider: &'static str) -> impl IntoView {
    let state = AppState::expect();
    if message == tauri_bridge::CANCELLED {
        return view! { <div class="p-3 italic text-zinc-500 dark:text-zinc-400">"Cancelled."</div> }.into_any();
    }
    // Most failures of services with a key have to do with that key.
    let has_keys = gadgets_general::providers().iter().any(|p| p.name == provider && !p.keys.is_empty());
    view! {
        <div class="p-3">
            <div class="text-rose-600 dark:text-rose-400 break-words">{message}</div>
            {has_keys.then(|| view! {
                <button
                    class="mt-2 text-xs underline text-zinc-500 dark:text-zinc-400"
                    on:click=move |_| state.settings_open.set(Some(provider.to_string()))
                >"Open settings for " {provider}</button>
            })}
        </div>
    }.into_any()
}

#[component]
fn Row(run: StoredValue<LookupRun>, index: usize, found: Found) -> impl IntoView {
    let state = AppState::expect();
    let entity = EntityType::from_name(&found.entity);
    let (heading, kind) = match found.entity.as_str() {
        SELF => ("Details for this node".to_string(), "Details"),
        MATCH => (found.value.clone(), "Possible match"),
        _ => (found.value.clone(), entity.map_or("Unknown type", |e| e.label())),
    };
    let annotation = lookup::is_annotation(&found);
    let is_added = move || run.with_value(|r| lookup::is_added(state, r, index, true));
    let hint = move || match (annotation, is_added()) {
        (true, false) => "Click to save these details on the node",
        (true, true) => "Saved on the node",
        (false, false) => "Click to add to the graph",
        (false, true) => "Click to remove from the graph",
    };
    let class = move || {
        let base = "px-3 py-2 cursor-pointer transition-colors border-l-2";
        if is_added() {
            format!("{base} border-emerald-500 bg-emerald-500/10 hover:bg-emerald-500/15")
        } else {
            format!("{base} border-transparent hover:bg-zinc-50 dark:hover:bg-zinc-800/50")
        }
    };
    // Details are the whole point of an annotation; for nodes a few will do.
    let shown = if annotation { usize::MAX } else { 4 };
    let details: Vec<(String, String)> =
        found.properties.iter().filter(|(k, _)| k != "Favicon").take(shown).cloned().collect();
    let link = lookup::link(&found);

    view! {
        <li class=class title=hint on:click=move |_| lookup::toggle(state, &run.get_value(), index)>
            <div class="flex items-center gap-2">
                <span class="shrink-0 text-orange-500">
                    {match entity {
                        Some(e) => view! { <EntityIcon entity=e class="w-4 h-4".to_string() /> }.into_any(),
                        None => view! { <span class="block w-4 h-4 text-center leading-none">"•"</span> }.into_any(),
                    }}
                </span>
                <span class="font-medium truncate flex-1">{heading}</span>
                <Show when=is_added fallback=|| ()>
                    <span class="shrink-0 text-emerald-600 dark:text-emerald-400">
                        <IconCheck class="w-4 h-4".to_string() />
                    </span>
                </Show>
                <span class="shrink-0 text-xs text-zinc-500 dark:text-zinc-400">{kind}</span>
                {link.map(|url| {
                    let title = format!("Open {url}");
                    view! {
                        <button
                            class="shrink-0 text-zinc-400 hover:text-zinc-900 dark:hover:text-white"
                            title=title
                            on:click=move |ev: web_sys::MouseEvent| {
                                ev.stop_propagation();
                                open(url.clone());
                            }
                        ><IconExternalLink class="w-4 h-4".to_string() /></button>
                    }
                })}
            </div>
            {details.into_iter().map(|(k, v)| view! {
                <div class="text-xs truncate text-zinc-500 dark:text-zinc-400" style="padding-left: 24px;">
                    {k} ": " {v}
                </div>
            }).collect_view()}
        </li>
    }
}

/// Open a web page, and say so if that fails.
pub fn open(url: String) {
    spawn_local(async move {
        if let (Err(e), Some(w)) = (tauri_bridge::open_link(url).await, web_sys::window()) {
            let _ = w.alert_with_message(&format!("Could not open the link:\n{e}"));
        }
    });
}
