//! Right-click context menu for graph nodes.
//!
//! The menu is a `position: fixed` div rendered at app-root level (not
//! inside the SVG viewport) so it's unaffected by pan/zoom. Visibility is
//! driven by `AppState.context_menu`. Dismissal mirrors the menu-bar
//! pattern: outside click or Escape clears the signal.

use leptos::prelude::*;
use wasm_bindgen::{closure::Closure, JsCast};
use web_sys::Element;

use gadgets_general::{Gadget, Provider};

use crate::components::icons::{IconChevronRight, IconLock, IconSearch};
use crate::gadgets::{gadgets_for, GadgetDef};
use crate::lookup;
use crate::state::{AppState, ContextMenuState, Node, NodeId};

/// Menu size. Used to clamp the on-screen position so the menu never
/// renders off-screen or under the right sidebar. The list scrolls.
const MENU_WIDTH: f64 = 320.0;
const MENU_HEIGHT: f64 = 440.0;
/// Right sidebar width from `right_sidebar.rs` — duplicated here rather
/// than imported so this file stays self-contained.
const RIGHT_SIDEBAR_WIDTH: f64 = 288.0;

#[component]
pub fn NodeContextMenu() -> impl IntoView {
    let state = AppState::expect();

    // Dismiss on outside-click / Escape. Mirrors `menu_bar.rs:21–47`.
    Effect::new(move |_| {
        let Some(window) = web_sys::window() else { return };
        let mousedown =
            Closure::<dyn Fn(web_sys::MouseEvent)>::new(move |ev: web_sys::MouseEvent| {
                if state.context_menu.get_untracked().is_none() {
                    return;
                }
                let Some(target) = ev.target() else { return };
                let Ok(el) = target.dyn_into::<Element>() else { return };
                if el.closest(".gadget-context-menu").ok().flatten().is_none() {
                    state.context_menu.set(None);
                }
            });
        let _ = window
            .add_event_listener_with_callback("mousedown", mousedown.as_ref().unchecked_ref());
        mousedown.forget();

        let keydown = Closure::<dyn Fn(web_sys::KeyboardEvent)>::new(
            move |ev: web_sys::KeyboardEvent| {
                if ev.key() == "Escape" {
                    state.context_menu.set(None);
                }
            },
        );
        let _ =
            window.add_event_listener_with_callback("keydown", keydown.as_ref().unchecked_ref());
        keydown.forget();
    });

    let visible = move || state.context_menu.get().is_some();

    view! {
        <Show when=visible fallback=|| ()>
            {move || state.context_menu.get().map(|ctx| view! {
                <MenuBody ctx=ctx />
            })}
        </Show>
    }
}

#[component]
fn MenuBody(ctx: ContextMenuState) -> impl IntoView {
    let state = AppState::expect();
    let sweeps = gadgets_for(ctx.entity_type);
    // What works right away comes first, then what still needs a key.
    let mut groups: Vec<(&'static Provider, Vec<&'static Gadget>, bool)> = state.gadget_settings.with_untracked(|s| {
        gadgets_general::gadgets_for(&ctx.entity_type.name()).into_iter().map(|(p, g)| (p, g, s.is_ready(p))).collect()
    });
    groups.sort_by_key(|(_, _, ready)| !ready);
    let query = RwSignal::new(String::new());
    let empty = sweeps.is_empty() && groups.is_empty();

    // Clamp position so the menu stays fully visible.
    let (vw, vh) = viewport_size();
    let x_max = vw - MENU_WIDTH - RIGHT_SIDEBAR_WIDTH - 8.0;
    let y_max = vh - MENU_HEIGHT - 8.0;
    let x = ctx.screen_pos.0.clamp(4.0, x_max.max(4.0));
    let y = ctx.screen_pos.1.clamp(4.0, y_max.max(4.0));

    let style = format!(
        "position: fixed; left: {x}px; top: {y}px; width: {MENU_WIDTH}px; max-height: {MENU_HEIGHT}px; z-index: 1000;"
    );

    // Entity label for the header — read from AppState rather than
    // storing it in ContextMenuState, since it may change (properties are
    // editable).
    let node_id = ctx.node_id;
    let header = move || -> String {
        state
            .nodes
            .with(|m| m.get(&node_id).cloned())
            .map(|n: Node| {
                let name = n
                    .properties
                    .values()
                    .next()
                    .cloned()
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| n.entity_type.label().to_string());
                format!("{} · {}", n.entity_type.label(), name)
            })
            .unwrap_or_else(|| "Node".to_string())
    };

    view! {
        <div
            class="gadget-context-menu flex flex-col \
                   rounded-md shadow-xl \
                   bg-white dark:bg-zinc-900 \
                   border border-zinc-200 dark:border-zinc-700 \
                   text-sm text-zinc-700 dark:text-zinc-200 \
                   overflow-hidden select-none"
            style=style
            on:contextmenu=|ev: web_sys::MouseEvent| ev.prevent_default()
        >
            <div class="px-3 py-2 truncate shrink-0 border-b border-zinc-200 dark:border-zinc-700 \
                        text-xs text-zinc-500 dark:text-zinc-400">
                {header}
            </div>
            {if empty {
                view! {
                    <div class="px-3 py-3 text-zinc-400 dark:text-zinc-500 italic">
                        "No gadgets for this entity type"
                    </div>
                }.into_any()
            } else {
                view! {
                    <div class="relative shrink-0 p-2 border-b border-zinc-200 dark:border-zinc-700">
                        <span class="absolute inset-y-0 left-4 flex items-center text-zinc-400 pointer-events-none">
                            <IconSearch class="w-4 h-4".to_string() />
                        </span>
                        <input
                            type="text"
                            placeholder="Search gadgets…"
                            prop:value=move || query.get()
                            on:input=move |ev| query.set(event_target_value(&ev))
                            class="w-full text-sm py-1 pr-2 rounded \
                                   bg-white dark:bg-zinc-900 \
                                   border border-zinc-300 dark:border-zinc-700 \
                                   text-zinc-900 dark:text-zinc-100 \
                                   focus:outline-none focus:border-orange-500"
                            style="padding-left: 28px;"
                        />
                    </div>
                    <div class="flex-1 overflow-y-auto" style="overscroll-behavior: contain;">
                        <ul>
                            {sweeps.into_iter().map(|g| view! {
                                <Show when=move || matches(query, g.label, g.description) fallback=|| ()>
                                    <GadgetMenuItem gadget=g />
                                </Show>
                            }).collect_view()}
                        </ul>
                        {groups.into_iter().map(|(provider, gadgets, ready)| view! {
                            <ProviderGroup provider=provider gadgets=gadgets ready=ready query=query node_id=node_id />
                        }).collect_view()}
                    </div>
                }.into_any()
            }}
        </div>
    }
}

/// Does every word typed appear in the gadget's name or its source's?
fn matches(query: RwSignal<String>, label: &str, source: &str) -> bool {
    let text = format!("{label} {source}").to_lowercase();
    query.with(|q| q.to_lowercase().split_whitespace().all(|w| text.contains(w)))
}

/// One source and its gadgets. Folded until
/// clicked or searched.
#[component]
fn ProviderGroup(
    provider: &'static Provider,
    gadgets: Vec<&'static Gadget>,
    ready: bool,
    query: RwSignal<String>,
    node_id: NodeId,
) -> impl IntoView {
    let state = AppState::expect();
    let unfolded = RwSignal::new(false);
    let shown = Memo::new(move |_| {
        (0..gadgets.len()).filter(|i| matches(query, gadgets[*i].label, provider.name)).map(|i| gadgets[i].id(provider)).collect::<Vec<_>>()
    });
    let searching = move || query.with(|q| !q.trim().is_empty());
    let open = move || searching() || unfolded.get();
    let chevron = move || format!("w-4 h-4 transition-transform {}", if open() { "rotate-90" } else { "" });
    let setup = move |ev: web_sys::MouseEvent| {
        ev.stop_propagation();
        state.context_menu.set(None);
        state.settings_open.set(Some(provider.name.to_string()));
    };

    view! {
        <Show when=move || shown.with(|s| !s.is_empty()) fallback=|| ()>
            <div
                class="flex items-center gap-1.5 px-2 py-1.5 cursor-pointer \
                       border-t border-zinc-100 dark:border-zinc-800 \
                       hover:bg-zinc-100 dark:hover:bg-zinc-800"
                title=provider.about
                data-group=provider.id
                on:click=move |_| unfolded.update(|u| *u = !*u)
            >
                <span class="text-zinc-400 shrink-0">
                    {move || view! { <IconChevronRight class=chevron() /> }}
                </span>
                <span class="font-medium truncate flex-1">{provider.name}</span>
                {(!ready).then(|| view! {
                    <button
                        class="flex items-center gap-1 text-xs rounded px-1.5 \
                               text-amber-700 dark:text-amber-300 hover:bg-amber-500/15"
                        title="Needs an API key"
                        on:click=setup
                    >
                        <IconLock class="w-3 h-3".to_string() />
                        "Add key"
                    </button>
                })}
                <span class="text-xs text-zinc-500 dark:text-zinc-400">{move || shown.with(|s| s.len())}</span>
            </div>
            <Show when=open fallback=|| ()>
                <ul>
                    <For each=move || shown.get() key=|id| id.clone() let:id>
                        {gadgets_general::find(&id).map(|(_, g)| view! {
                            <LookupItem provider=provider gadget=g ready=ready node_id=node_id />
                        })}
                    </For>
                </ul>
            </Show>
        </Show>
    }
}

#[component]
fn LookupItem(provider: &'static Provider, gadget: &'static Gadget, ready: bool, node_id: NodeId) -> impl IntoView {
    let state = AppState::expect();
    let on_click = move |_| {
        state.context_menu.set(None);
        if ready {
            lookup::start(state, provider, gadget, node_id);
        } else {
            state.settings_open.set(Some(provider.name.to_string()));
        }
    };
    let class = format!(
        "flex items-baseline gap-2 py-1.5 pr-3 cursor-pointer hover:bg-zinc-100 dark:hover:bg-zinc-800 {}",
        if ready { "" } else { "text-zinc-400 dark:text-zinc-500" }
    );
    view! {
        <li class=class style="padding-left: 30px;" data-gadget=gadget.id(provider) on:click=on_click>
            <span class="flex-1">{gadget.label} {(!gadget.ask.is_empty()).then_some("…")}</span>
            {gadget.direct.then(|| view! {
                <span
                    class="text-xs text-zinc-500 dark:text-zinc-400"
                    title="Connects to the host itself, which can notice"
                >"direct"</span>
            })}
        </li>
    }
}

#[component]
fn GadgetMenuItem(gadget: &'static GadgetDef) -> impl IntoView {
    let state = AppState::expect();
    let on_click = move |_ev: web_sys::MouseEvent| {
        // Capture the target node before closing the menu (which zeros
        // ctx).
        let ctx = state.context_menu.get_untracked();
        state.context_menu.set(None);
        let Some(ctx) = ctx else { return };
        let node = state.nodes.with_untracked(|m| m.get(&ctx.node_id).cloned());
        let Some(node) = node else { return };
        (gadget.run)(state, &node);
    };

    view! {
        <li
            class="px-3 py-2 cursor-pointer \
                   hover:bg-zinc-100 dark:hover:bg-zinc-800 \
                   flex flex-col gap-0.5"
            data-gadget=gadget.id
            on:click=on_click
        >
            <span class="font-medium">{gadget.label}</span>
            <span class="text-xs text-zinc-500 dark:text-zinc-400">
                {gadget.description}
            </span>
        </li>
    }
}

/// Read `(innerWidth, innerHeight)` as f64, with safe fallbacks.
fn viewport_size() -> (f64, f64) {
    let Some(w) = web_sys::window() else {
        return (1920.0, 1080.0);
    };
    let vw = w.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1920.0);
    let vh = w
        .inner_height()
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(1080.0);
    (vw, vh)
}
