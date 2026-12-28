//! Small form for gadgets that need more than the node itself.

use gadgets_general::{Gadget, Provider};
use leptos::prelude::*;

use crate::lookup;
use crate::state::{AppState, NodeId};

#[component]
pub fn GadgetPromptDialog() -> impl IntoView {
    let state = AppState::expect();
    move || {
        let prompt = state.gadget_prompt.get()?;
        let (provider, gadget) = gadgets_general::find(&prompt.gadget)?;
        Some(view! { <Form provider=provider gadget=gadget node_id=prompt.node_id /> })
    }
}

#[component]
fn Form(provider: &'static Provider, gadget: &'static Gadget, node_id: NodeId) -> impl IntoView {
    let state = AppState::expect();
    // Start from what the node already has.
    let fields: Vec<(&'static str, RwSignal<String>)> = gadget
        .ask
        .iter()
        .map(|name| {
            let have = state.nodes.with_untracked(|m| m.get(&node_id).and_then(|n| n.properties.get(*name).cloned()));
            (*name, RwSignal::new(have.unwrap_or_default()))
        })
        .collect();

    let values = fields.clone();
    let submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let extra = values.iter().map(|(k, v)| (k.to_string(), v.get_untracked().trim().to_string())).filter(|(_, v)| !v.is_empty()).collect();
        state.gadget_prompt.set(None);
        lookup::run(state, provider, gadget, node_id, extra);
    };
    let close = move |_| state.gadget_prompt.set(None);

    view! {
        <div class="fixed inset-0 flex items-center justify-center bg-black/50" style="z-index: 1050;">
            <form
                on:submit=submit
                on:keydown=move |ev: web_sys::KeyboardEvent| if ev.key() == "Escape" { state.gadget_prompt.set(None) }
                class="rounded-lg shadow-2xl p-4 text-sm \
                       bg-white dark:bg-zinc-900 border border-zinc-200 dark:border-zinc-700 \
                       text-zinc-700 dark:text-zinc-200"
                style="width: 360px;"
            >
                <div class="font-medium">{gadget.label}</div>
                <div class="text-xs text-zinc-500 dark:text-zinc-400 mb-3">{provider.name}</div>
                {fields.into_iter().enumerate().map(|(i, (name, value))| view! {
                    <label class="block mb-3">
                        <span class="block text-xs text-zinc-500 dark:text-zinc-400 mb-1">{name}</span>
                        <input
                            type="text"
                            autofocus=i == 0
                            prop:value=move || value.get()
                            on:input=move |ev| value.set(event_target_value(&ev))
                            class="w-full px-2 py-1 rounded-sm \
                                   bg-white dark:bg-zinc-900 \
                                   border border-zinc-300 dark:border-zinc-700 \
                                   text-zinc-900 dark:text-zinc-100 \
                                   focus:outline-none focus:border-orange-500"
                        />
                    </label>
                }).collect_view()}
                <div class="flex justify-end gap-2">
                    <button
                        type="button"
                        class="px-3 py-1 rounded border border-zinc-300 dark:border-zinc-700 \
                               hover:bg-zinc-100 dark:hover:bg-zinc-800"
                        on:click=close
                    >"Cancel"</button>
                    <button type="submit" class="px-3 py-1 rounded bg-orange-500 text-white hover:bg-orange-600">"Run"</button>
                </div>
            </form>
        </div>
    }
}
