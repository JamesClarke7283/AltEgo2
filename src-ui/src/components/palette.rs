//! Left sidebar "ENTITY PALETTE". Entities grouped into collapsible
//! categories, with a pinned search box that filters across all of them.
//! Categories start collapsed; searching opens the ones that have matches.

use std::collections::HashSet;

use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::components::icons::{EntityIcon, IconChevronRight, IconSearch};
use crate::entities::{EntityCategory, EntityType};

/// MIME type used in the drag-data transfer to identify an AltEgo entity
/// being dragged. The canvas drop handler parses this.
pub const DRAG_MIME: &str = "application/x-altego-entity";

#[component]
pub fn EntityPalette() -> impl IntoView {
    let query = RwSignal::new(String::new());

    let expanded = RwSignal::new(HashSet::<EntityCategory>::new());

    let has_query = move || !query.with(|q| q.trim().is_empty());
    let empty = move || query.with(|q| !EntityType::ALL.iter().any(|e| e.matches(q)));

    let all_expanded = move || expanded.with(|s| s.len() == EntityCategory::ALL.len());
    let on_toggle_all = move |_| {
        if all_expanded() {
            expanded.set(HashSet::new());
        } else {
            expanded.set(EntityCategory::ALL.into_iter().collect());
        }
    };

    let on_input = move |ev: web_sys::Event| {
        let v = event_target_value(&ev);
        query.set(v);
    };

    let on_clear = move |_| query.set(String::new());


    view! {
        <aside class="w-60 shrink-0 flex flex-col overflow-hidden \
                      bg-zinc-100 dark:bg-zinc-950 \
                      border-r border-zinc-200 dark:border-zinc-800 \
                      text-zinc-900 dark:text-zinc-100">
            <div class="px-4 pt-4 pb-2 flex items-center justify-between \
                        text-zinc-500 dark:text-zinc-400">
                <span class="text-xs font-semibold tracking-[0.2em]">"ENTITY PALETTE"</span>
                // Searching decides what is open, so there is nothing to toggle.
                <Show when=move || !has_query() fallback=|| ()>
                    <button
                        class="text-[11px] hover:text-zinc-900 dark:hover:text-zinc-100"
                        on:click=on_toggle_all
                    >
                        {move || if all_expanded() { "Collapse" } else { "Expand" }}
                    </button>
                </Show>
            </div>
            <div class="px-3 pb-2">
                <div class="relative">
                    <span class="absolute inset-y-0 left-2 flex items-center \
                                 text-zinc-400 dark:text-zinc-500 pointer-events-none">
                        <IconSearch class="w-4 h-4".to_string() />
                    </span>
                    <input
                        type="text"
                        placeholder="Search entities…"
                        prop:value=move || query.get()
                        on:input=on_input
                        class="w-full text-sm pl-7 pr-7 py-1 rounded \
                               bg-white dark:bg-zinc-900 \
                               border border-zinc-300 dark:border-zinc-700 \
                               text-zinc-900 dark:text-zinc-100 \
                               placeholder:text-zinc-400 dark:placeholder:text-zinc-500 \
                               focus:outline-none focus:border-orange-500"
                    />
                    <Show when=has_query fallback=|| ()>
                        <button
                            class="absolute inset-y-0 right-1 px-1 flex items-center \
                                   text-zinc-400 hover:text-zinc-600 \
                                   dark:text-zinc-500 dark:hover:text-zinc-300"
                            title="Clear search"
                            on:click=on_clear
                        >
                            "×"
                        </button>
                    </Show>
                </div>
            </div>
            <div class="flex-1 overflow-y-auto">
                <Show when=empty fallback=|| ()>
                    <div class="px-4 py-6 text-xs italic \
                                text-zinc-400 dark:text-zinc-600 text-center">
                        "No matches"
                    </div>
                </Show>
                {EntityCategory::ALL
                    .into_iter()
                    .map(|category| view! {
                        <CategorySection category=category query=query expanded=expanded />
                    })
                    .collect_view()}
            </div>
        </aside>
    }
}

/// One collapsible category. Hidden entirely when a search has no matches
/// in it; forced open when a search does.
#[component]
fn CategorySection(
    category: EntityCategory,
    query: RwSignal<String>,
    expanded: RwSignal<HashSet<EntityCategory>>,
) -> impl IntoView {
    let mut entities: Vec<EntityType> = EntityType::ALL
        .iter()
        .copied()
        .filter(|e| e.category() == category)
        .collect();
    entities.sort_by_key(|e| e.label());

    let visible = Memo::new(move |_| {
        query.with(|q| {
            entities
                .iter()
                .copied()
                .filter(|e| e.matches(q))
                .collect::<Vec<_>>()
        })
    });

    let searching = move || !query.with(|q| q.trim().is_empty());
    let open = Memo::new(move |_| searching() || expanded.with(|s| s.contains(&category)));
    let has_entities = move || visible.with(|v| !v.is_empty());

    let on_toggle = move |_| {
        if searching() {
            return;
        }
        expanded.update(|s| {
            if !s.remove(&category) {
                s.insert(category);
            }
        });
    };

    view! {
        <Show when=has_entities fallback=|| ()>
            <section>
                <button
                    class="sticky top-0 z-10 w-full flex items-center gap-2 px-3 py-1.5 text-left \
                           bg-zinc-200 dark:bg-zinc-900 \
                           border-b border-zinc-300 dark:border-zinc-800 \
                           hover:bg-zinc-300 dark:hover:bg-zinc-800"
                    aria-expanded=move || open.get().to_string()
                    on:click=on_toggle
                >
                    <span
                        class="shrink-0 text-zinc-500 dark:text-zinc-400 transition-transform"
                        class:rotate-90=move || open.get()
                    >
                        <IconChevronRight class="w-3.5 h-3.5".to_string() />
                    </span>
                    <span class="flex-1 text-xs font-semibold truncate">{category.label()}</span>
                    <span class="text-[11px] tabular-nums text-zinc-500 dark:text-zinc-400">
                        {move || visible.with(|v| v.len())}
                    </span>
                </button>
                <Show when=move || open.get() fallback=|| ()>
                    <For
                        each=move || visible.get()
                        key=|e| e.as_str()
                        children=move |e| view! { <PaletteRow entity=e /> }
                    />
                </Show>
            </section>
        </Show>
    }
}

#[component]
fn PaletteRow(entity: EntityType) -> impl IntoView {
    let on_dragstart = move |ev: web_sys::DragEvent| {
        if let Some(dt) = ev.data_transfer() {
            let _ = dt.set_data(DRAG_MIME, entity.as_str());
            // Fallback MIME some browsers require.
            let _ = dt.set_data("text/plain", entity.as_str());
            dt.set_effect_allowed("copy");
        }
    };

    view! {
        <div
            draggable="true"
            data-entity=entity.as_str()
            title=entity.label()
            on:dragstart=on_dragstart
            class="flex items-center gap-3 pl-6 pr-4 py-1.5 cursor-grab \
                   hover:bg-zinc-200/60 dark:hover:bg-zinc-800/60 \
                   active:cursor-grabbing"
        >
            <span class="text-zinc-600 dark:text-zinc-300 shrink-0">
                <EntityIcon entity=entity class="w-5 h-5".to_string() />
            </span>
            <span class="text-sm truncate">{entity.label()}</span>
        </div>
    }
}

fn event_target_value(ev: &web_sys::Event) -> String {
    ev.target()
        .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok())
        .map(|el| el.value())
        .unwrap_or_default()
}
