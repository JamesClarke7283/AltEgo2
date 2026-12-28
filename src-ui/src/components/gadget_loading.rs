//! The loading screen shown while a gadget runs.
//!
//! Hiding it leaves the gadget running: the results panel takes over.

use std::time::Duration;

use leptos::prelude::*;

use crate::components::icons::IconSpinner;
use crate::lookup;
use crate::state::{AppState, LoadingScreen};

#[component]
pub fn GadgetLoading() -> impl IntoView {
    let state = AppState::expect();
    move || state.loading.get().map(|screen| view! { <Screen screen=screen /> })
}

#[component]
fn Screen(screen: LoadingScreen) -> impl IntoView {
    let state = AppState::expect();
    let started = screen.started;
    let seconds = RwSignal::new(0u32);
    if let Ok(timer) = set_interval(
        move || seconds.set(((js_sys::Date::now() - started) / 1000.0).max(0.0) as u32),
        Duration::from_millis(250),
    ) {
        on_cleanup(move || timer.clear());
    }
    let elapsed = move || match seconds.get() {
        s if s < 60 => format!("{s} s"),
        s => format!("{} min {:02} s", s / 60, s % 60),
    };
    let run_id = screen.run_id.clone();

    view! {
        <div
            class="fixed inset-0 flex items-center justify-center bg-black/50"
            style="z-index: 1100;"
            data-loading="true"
        >
            <div
                role="status"
                class="flex flex-col items-center gap-3 px-8 py-6 rounded-lg shadow-2xl text-center \
                       bg-white dark:bg-zinc-900 border border-zinc-200 dark:border-zinc-700 \
                       text-zinc-700 dark:text-zinc-200"
                style="width: 320px;"
            >
                <span class="text-orange-500">
                    <IconSpinner class="w-10 h-10 animate-spin".to_string() />
                </span>
                <div class="font-medium break-words" style="max-width: 100%;">{screen.title}</div>
                <div class="text-xs text-zinc-500 dark:text-zinc-400">
                    {screen.provider} " · " {elapsed}
                </div>
                <div class="flex gap-2 mt-2 text-sm">
                    <button
                        class="px-3 py-1 rounded border border-zinc-300 dark:border-zinc-700 \
                               hover:bg-zinc-100 dark:hover:bg-zinc-800"
                        title="Keep it running in the background"
                        on:click=move |_| state.loading.set(None)
                    >"Hide"</button>
                    <button
                        class="px-3 py-1 rounded border border-zinc-300 dark:border-zinc-700 \
                               hover:bg-zinc-100 dark:hover:bg-zinc-800"
                        on:click=move |_| {
                            state.active_gadget_run.set(None);
                            lookup::cancel(state, run_id.clone());
                        }
                    >"Cancel"</button>
                </div>
            </div>
        </div>
    }
}
