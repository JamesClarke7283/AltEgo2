//! The settings dialog behind the cog in the title bar. One tab for gadgets
//! (API keys, search engine, result limit) and one for the MCP server.
//!
//! The backend keeps the keys. This side only learns which ones are saved.

use gadgets_general::{DEFAULT_LIMIT, KeyField, MAX_LIMIT, Provider, SearchEngine, SettingsView};
use leptos::prelude::*;
use wasm_bindgen_futures::spawn_local;

use crate::components::gadget_results::open;
use crate::components::icons::{IconExternalLink, IconSearch};
use crate::components::mcp_settings::McpSettings;
use crate::state::AppState;
use crate::tauri_bridge;

pub const INPUT: &str = "px-2 py-1 rounded-sm text-sm bg-white dark:bg-zinc-900 \
                     border border-zinc-300 dark:border-zinc-700 \
                     text-zinc-900 dark:text-zinc-100 \
                     focus:outline-none focus:border-orange-500";
pub const BUTTON: &str = "px-2 py-1 rounded text-sm border border-zinc-300 dark:border-zinc-700 \
                      hover:bg-zinc-100 dark:hover:bg-zinc-800";

/// Learn at startup which keys are saved, for the lock marks in the menu.
pub fn load_settings(state: AppState) {
    spawn_local(async move {
        match tauri_bridge::gadget_settings().await {
            Ok(view) => state.gadget_settings.set(view),
            Err(e) => log::error!("[settings] {e}"),
        }
    });
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Gadgets,
    Mcp,
}

#[component]
pub fn SettingsDialog() -> impl IntoView {
    let state = AppState::expect();
    move || state.settings_open.get().map(|query| view! { <Dialog query=query /> })
}

#[component]
fn Dialog(query: String) -> impl IntoView {
    let state = AppState::expect();
    let query = RwSignal::new(query);
    let error = RwSignal::new(None::<String>);
    let tab = RwSignal::new(Tab::Gadgets);
    let close = move || state.settings_open.set(None);

    // The settings file may have been unreadable at startup; say so here.
    spawn_local(async move {
        match tauri_bridge::gadget_settings().await {
            Ok(view) => state.gadget_settings.set(view),
            Err(e) => {
                error.try_set(Some(e));
            }
        }
    });

    let escape = window_event_listener(leptos::ev::keydown, move |ev| {
        if ev.key() == "Escape" {
            close();
        }
    });
    on_cleanup(move || escape.remove());

    view! {
        <div
            class="fixed inset-0 flex items-center justify-center bg-black/50"
            style="z-index: 1060;"
            data-settings="true"
            on:mousedown=move |ev: web_sys::MouseEvent| if ev.target() == ev.current_target() { close() }
        >
            <div
                role="dialog"
                aria-label="Settings"
                class="flex flex-col rounded-lg shadow-2xl \
                       bg-white dark:bg-zinc-900 border border-zinc-200 dark:border-zinc-700 \
                       text-sm text-zinc-700 dark:text-zinc-200"
                style="width: 680px; max-width: 94vw; height: 82vh;"
            >
                <div class="flex items-center px-4 py-3 border-b border-zinc-200 dark:border-zinc-700">
                    <span class="font-semibold flex-1">"Settings"</span>
                    <button
                        class="text-zinc-500 hover:text-zinc-900 dark:hover:text-white rounded px-1 text-lg leading-none"
                        title="Close"
                        on:click=move |_| close()
                    >"×"</button>
                </div>
                <div class="flex gap-4 px-4 border-b border-zinc-200 dark:border-zinc-700" role="tablist">
                    {[(Tab::Gadgets, "Gadgets"), (Tab::Mcp, "MCP server")].map(|(t, label)| view! {
                        <button
                            role="tab"
                            aria-selected=move || (tab.get() == t).to_string()
                            class=move || if tab.get() == t {
                                "py-2 border-b-2 border-orange-500 font-medium"
                            } else {
                                "py-2 border-b-2 border-transparent text-zinc-500 dark:text-zinc-400 \
                                 hover:text-zinc-900 dark:hover:text-white"
                            }
                            on:click=move |_| {
                                error.set(None);
                                tab.set(t);
                            }
                        >{label}</button>
                    })}
                </div>
                {move || error.get().map(|e| view! {
                    <div class="px-4 py-2 break-words text-rose-600 dark:text-rose-400 bg-rose-500/10">{e}</div>
                })}
                <div class="flex-1 overflow-y-auto px-4 py-4" role="tabpanel">
                    {move || match tab.get() {
                        Tab::Gadgets => view! { <GadgetSettings query=query error=error /> }.into_any(),
                        Tab::Mcp => view! { <McpSettings error=error /> }.into_any(),
                    }}
                </div>
            </div>
        </div>
    }
}

/// Search engine, result limit and API keys.
#[component]
fn GadgetSettings(query: RwSignal<String>, error: RwSignal<Option<String>>) -> impl IntoView {
    let state = AppState::expect();
    let mut listed: Vec<&'static Provider> =
        gadgets_general::providers().iter().copied().filter(|p| !p.keys.is_empty() && p.id != "search").collect();
    listed.sort_by_key(|p| p.name.to_lowercase());
    let total = listed.len();
    let ready = {
        let listed = listed.clone();
        move || state.gadget_settings.with(|s| listed.iter().filter(|p| p.keys.iter().any(|k| s.has(p.id, k.id))).count())
    };
    let visible = Memo::new(move |_| {
        let q = query.get().to_lowercase();
        let words: Vec<&str> = q.split_whitespace().collect();
        listed
            .iter()
            .filter(|p| {
                let text = format!("{} {}", p.name, p.about).to_lowercase();
                words.iter().all(|w| text.contains(w))
            })
            .map(|p| p.id)
            .collect::<Vec<_>>()
    });

    view! {
        <Options error=error />

        <div class="flex items-baseline gap-2 mt-6 mb-1">
            <span class="font-medium">"API keys"</span>
            <span class="text-xs text-zinc-500 dark:text-zinc-400">
                {ready} " of " {total} " services have a key saved"
            </span>
        </div>
        <p class="text-xs text-zinc-500 dark:text-zinc-400 mb-3">
            "Keys are saved in a file on this computer that only your user account can read. "
            "Each one is sent only to the service it belongs to."
        </p>
        <div class="relative mb-3">
            <span class="absolute inset-y-0 left-2 flex items-center text-zinc-400 pointer-events-none">
                <IconSearch class="w-4 h-4".to_string() />
            </span>
            <input
                type="text"
                placeholder="Search services…"
                prop:value=move || query.get()
                on:input=move |ev| query.set(event_target_value(&ev))
                class=format!("w-full pl-7 {INPUT}")
                style="padding-left: 28px;"
            />
        </div>
        <For
            each=move || visible.get()
            key=|id| *id
            let:id
        >
            {gadgets_general::providers().iter().find(|p| p.id == id).map(|p| view! {
                <ProviderKeys provider=p error=error />
            })}
        </For>
        <Show when=move || visible.with(|v| v.is_empty()) fallback=|| ()>
            <div class="py-4 text-center italic text-zinc-500 dark:text-zinc-400">
                "No service with a key matches. Many gadgets work without one."
            </div>
        </Show>
    }
}

/// Apply a settings change from the backend, or show why it failed.
fn apply(state: AppState, error: RwSignal<Option<String>>, result: Result<SettingsView, String>) -> bool {
    match result {
        Ok(view) => {
            state.gadget_settings.set(view);
            error.try_set(None);
            true
        }
        Err(e) => {
            error.try_set(Some(e));
            false
        }
    }
}

#[component]
fn Options(error: RwSignal<Option<String>>) -> impl IntoView {
    let state = AppState::expect();
    let engine = move || state.gadget_settings.with(|s| s.search_engine);
    let has_brave = move || state.gadget_settings.with(|s| s.has("search", "brave_key"));
    let save = move |engine: SearchEngine, limit: u32| {
        spawn_local(async move {
            let result = tauri_bridge::gadget_set_options(engine, limit).await;
            apply(state, error, result);
        });
    };
    let limit = move || match state.gadget_settings.with(|s| s.limit) {
        0 => DEFAULT_LIMIT,
        n => n,
    };
    let choice = move |value: SearchEngine, label: &'static str, about: &'static str| {
        view! {
            <label class="flex items-start gap-2 py-1">
                <input
                    type="radio"
                    name="search-engine"
                    class="mt-1"
                    prop:checked=move || engine() == value
                    on:change=move |_| save(value, limit())
                />
                <span>
                    {label}
                    <span class="block text-xs text-zinc-500 dark:text-zinc-400">{about}</span>
                </span>
            </label>
        }
    };
    let brave = gadgets_general::providers().iter().find(|p| p.id == "search");

    view! {
        <div class="font-medium mb-1">"Web search"</div>
        {choice(SearchEngine::DuckDuckGo, "DuckDuckGo", "Free, no key needed.")}
        {choice(SearchEngine::Brave, "Brave Search", "Uses your own Brave Search API key.")}
        <Show when=move || engine() == SearchEngine::Brave && !has_brave() fallback=|| ()>
            <div class="text-xs text-amber-700 dark:text-amber-300 mb-1">
                "Add your Brave key below, or searches will fail."
            </div>
        </Show>
        {brave.map(|p| view! { <ProviderKeys provider=p error=error /> })}

        <label class="flex items-center gap-2 mt-4">
            <span class="font-medium">"Results per run"</span>
            <input
                type="number"
                min="1"
                max=MAX_LIMIT.to_string()
                prop:value=move || limit().to_string()
                on:change=move |ev| {
                    let n = event_target_value(&ev).trim().parse::<u32>().unwrap_or(DEFAULT_LIMIT);
                    save(engine(), n.clamp(1, MAX_LIMIT));
                }
                class=INPUT
                style="width: 80px;"
            />
            <span class="text-xs text-zinc-500 dark:text-zinc-400">"Up to " {MAX_LIMIT}</span>
        </label>
    }
}

#[component]
fn ProviderKeys(provider: &'static Provider, error: RwSignal<Option<String>>) -> impl IntoView {
    view! {
        <div
            class="rounded border border-zinc-200 dark:border-zinc-800 px-3 py-2 mb-2"
            data-provider=provider.id
        >
            <div class="flex items-center gap-2">
                <span class="font-medium flex-1">{provider.name}</span>
                <button
                    class="flex items-center gap-1 text-xs text-orange-600 dark:text-orange-400 hover:underline"
                    title=provider.site
                    on:click=move |_| open(provider.site.to_string())
                >
                    "Get a key"
                    <IconExternalLink class="w-3 h-3".to_string() />
                </button>
            </div>
            <div class="text-xs text-zinc-500 dark:text-zinc-400 mb-2">{provider.about}</div>
            {provider.keys.iter().map(|k| view! {
                <KeyRow provider=provider field=k error=error />
            }).collect_view()}
        </div>
    }
}

#[component]
fn KeyRow(
    provider: &'static Provider,
    field: &'static KeyField,
    error: RwSignal<Option<String>>,
) -> impl IntoView {
    let state = AppState::expect();
    let typed = RwSignal::new(String::new());
    let saved = Memo::new(move |_| state.gadget_settings.with(|s| s.has(provider.id, field.id)));
    let send = move |value: String| {
        spawn_local(async move {
            let result = tauri_bridge::gadget_set_key(provider.id, field.id, value).await;
            if apply(state, error, result) {
                // Do not keep the key around in the page.
                typed.try_set(String::new());
            }
        });
    };
    let submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let value = typed.get_untracked().trim().to_string();
        if !value.is_empty() {
            send(value);
        }
    };
    let label = if field.required { field.label.to_string() } else { format!("{} (optional)", field.label) };

    view! {
        <form class="flex items-center gap-2 mb-1" on:submit=submit>
            <label class="flex-1 min-w-0">
                <span class="block text-xs text-zinc-500 dark:text-zinc-400 mb-1">
                    {label}
                    <Show when=move || saved.get() fallback=|| ()>
                        <span class="text-emerald-600 dark:text-emerald-400">" · Saved"</span>
                    </Show>
                </span>
                <input
                    type=if field.secret { "password" } else { "text" }
                    autocomplete="off"
                    spellcheck="false"
                    placeholder=move || if saved.get() { "Type to replace" } else { "Not set" }
                    prop:value=move || typed.get()
                    on:input=move |ev| typed.set(event_target_value(&ev))
                    class=format!("w-full {INPUT}")
                />
            </label>
            <button type="submit" class=format!("self-end {BUTTON}")>"Save"</button>
            <Show when=move || saved.get() fallback=|| ()>
                <button
                    type="button"
                    class=format!("self-end {BUTTON}")
                    on:click=move |_| send(String::new())
                >"Remove"</button>
            </Show>
        </form>
    }
}
