//! The "MCP server" tab of the settings dialog: letting AI apps on this
//! computer work on the graph.

use leptos::prelude::*;
use serde_json::json;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

use crate::components::settings::{BUTTON, INPUT};
use crate::tauri_bridge::{self, McpAccess, McpView};

const HINT: &str = "text-xs text-zinc-500 dark:text-zinc-400";

#[component]
pub fn McpSettings(error: RwSignal<Option<String>>) -> impl IntoView {
    let view = RwSignal::new(None::<McpView>);
    let show = move |result: Result<McpView, String>| match result {
        Ok(v) => {
            view.try_set(Some(v));
            error.try_set(None);
        }
        Err(e) => {
            error.try_set(Some(e));
        }
    };
    spawn_local(async move { show(tauri_bridge::mcp_status().await) });

    let configure = move |change: &dyn Fn(&mut McpView)| {
        let Some(mut v) = view.get_untracked() else { return };
        change(&mut v);
        spawn_local(async move { show(tauri_bridge::mcp_configure(v.enabled, v.port, v.access).await) });
    };
    let get = move |field: fn(&McpView) -> bool| view.with(|v| v.as_ref().is_some_and(field));
    let access = move |field: fn(&mut McpAccess) -> &mut bool, on: bool| configure(&|v| *field(&mut v.access) = on);
    let address = Memo::new(move |_| view.with(|v| format!("http://127.0.0.1:{}/mcp", v.as_ref().map_or(0, |v| v.port))));
    let token = Memo::new(move |_| view.with(|v| v.as_ref().map(|v| v.token.clone()).unwrap_or_default()));
    let visible = RwSignal::new(false);
    let set_port = move |ev| match event_target_value(&ev).trim().parse::<u16>() {
        Ok(port) => configure(&|v| v.port = port),
        Err(_) => show(Err("Choose a port from 1024 to 65535.".into())),
    };

    view! {
        <div data-mcp="true">
            <p class="mb-3">
                "Let AI apps on this computer, such as Claude Code, read your graph, add to it and run gadgets. \
                 They connect with MCP, the Model Context Protocol."
            </p>

            <Switch
                name="enabled"
                label="Allow apps to connect"
                about="Only programs on this computer that have the access token get in."
                on=Signal::derive(move || get(|v| v.enabled))
                change=Callback::new(move |on| configure(&|v| v.enabled = on))
            />
            <div class="flex items-center gap-2 mt-1 mb-4" data-mcp-status="true">
                {move || view.get().map(|v| {
                    let (dot, text) = match (&v.error, v.running) {
                        (Some(e), _) => ("bg-rose-500", e.clone()),
                        (None, true) => ("bg-emerald-500", format!("Running at {}", address.get())),
                        (None, false) => ("bg-zinc-400", "Off".to_string()),
                    };
                    view! {
                        <span class=format!("w-2 h-2 rounded-full shrink-0 {dot}")></span>
                        <span class="text-xs">{text}</span>
                    }
                })}
            </div>

            <div class="font-medium mb-1">"Connected apps may"</div>
            <Switch
                name="edit"
                label="Change the graph"
                about="Add, edit, connect and remove nodes. You can undo what they do. Without this they can only read."
                on=Signal::derive(move || get(|v| v.access.edit))
                change=Callback::new(move |on| access(|a| &mut a.edit, on))
            />
            <Switch
                name="gadgets"
                label="Run gadgets"
                about="Uses your saved API keys, and may use up credit you have there. The apps never see the keys."
                on=Signal::derive(move || get(|v| v.access.gadgets))
                change=Callback::new(move |on| access(|a| &mut a.gadgets, on))
            />
            <p class=format!("mt-1 mb-4 {HINT}")>
                "What an app reads here, such as names, notes and gadget results, goes to the AI service it uses."
            </p>

            <label class="flex items-center gap-2 mb-4">
                <span class="font-medium">"Port"</span>
                <input
                    type="number"
                    min="1024"
                    max="65535"
                    data-mcp-port="true"
                    prop:value=move || view.with(|v| v.as_ref().map(|v| v.port.to_string()).unwrap_or_default())
                    on:change=set_port
                    class=INPUT
                    style="width: 96px;"
                />
                <span class=HINT>"Change this if another program uses it. Apps then need the new address."</span>
            </label>

            <div class="font-medium mb-1">"Access token"</div>
            <div class="flex items-center gap-2 mb-1">
                <input
                    type=move || if visible.get() { "text" } else { "password" }
                    readonly
                    autocomplete="off"
                    data-mcp-token="true"
                    prop:value=move || token.get()
                    class=format!("flex-1 min-w-0 font-mono {INPUT}")
                />
                <button type="button" class=BUTTON on:click=move |_| visible.update(|v| *v = !*v)>
                    {move || if visible.get() { "Hide" } else { "Show" }}
                </button>
                <CopyButton text=Signal::derive(move || token.get()) />
                <button
                    type="button"
                    class=BUTTON
                    title="Apps that have the old token can no longer connect"
                    on:click=move |_| spawn_local(async move { show(tauri_bridge::mcp_new_token().await) })
                >"New token"</button>
            </div>
            <p class=format!("mb-4 {HINT}")>
                "Treat it like a password. A new one locks out every app until you give it the new token."
            </p>

            <div class="font-medium mb-1">"Set up an app"</div>
            <p class=format!("mb-2 {HINT}")>"The copied text includes your access token."</p>
            <Snippet
                title="Claude Code: run this in a terminal"
                text=Callback::new(move |token: String| claude_code(&address.get(), &token))
                token=token
            />
            <Snippet
                title="Apps that read an mcpServers file"
                text=Callback::new(move |token: String| servers_file(&address.get(), &token))
                token=token
            />
        </div>
    }
}

fn claude_code(address: &str, token: &str) -> String {
    format!("claude mcp add --transport http altego {address} --header \"Authorization: Bearer {token}\"")
}

fn servers_file(address: &str, token: &str) -> String {
    let server = json!({"type": "http", "url": address, "headers": {"Authorization": format!("Bearer {token}")}});
    serde_json::to_string_pretty(&json!({"mcpServers": {"altego": server}})).unwrap_or_default()
}

#[component]
fn Switch(
    name: &'static str,
    label: &'static str,
    about: &'static str,
    on: Signal<bool>,
    change: Callback<bool>,
) -> impl IntoView {
    let flip = move |ev: web_sys::Event| {
        let wanted = event_target_checked(&ev);
        // Show what is saved: it flips once the backend has done it.
        if let Some(input) = ev.target().and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok()) {
            input.set_checked(on.get_untracked());
        }
        change.run(wanted);
    };
    view! {
        <label class="flex items-start gap-2 py-1">
            <input
                type="checkbox"
                class="mt-1"
                data-mcp-switch=name
                prop:checked=move || on.get()
                on:change=flip
            />
            <span>
                {label}
                <span class=format!("block {HINT}")>{about}</span>
            </span>
        </label>
    }
}

/// Text to copy into another app. On screen the token is masked.
#[component]
fn Snippet(title: &'static str, text: Callback<String, String>, token: Memo<String>) -> impl IntoView {
    view! {
        <div class="rounded border border-zinc-200 dark:border-zinc-800 px-3 py-2 mb-2" data-mcp-snippet="true">
            <div class="flex items-center gap-2 mb-1">
                <span class="flex-1 text-xs">{title}</span>
                <CopyButton text=Signal::derive(move || text.run(token.get())) />
            </div>
            <pre
                class="text-xs font-mono whitespace-pre-wrap text-zinc-600 dark:text-zinc-300"
                style="overflow-wrap: anywhere;"
            >{move || text.run("••••••••".into())}</pre>
        </div>
    }
}

#[component]
fn CopyButton(text: Signal<String>) -> impl IntoView {
    let label = RwSignal::new("Copy");
    let click = move |_| {
        label.set(if copy(&text.get_untracked()) { "Copied" } else { "Failed" });
        let _ = set_timeout(
            move || {
                label.try_set("Copy");
            },
            std::time::Duration::from_millis(1500),
        );
    };
    view! { <button type="button" class=BUTTON on:click=click>{move || label.get()}</button> }
}

/// Copy through a hidden text field. The newer clipboard API asks for
/// permission or is missing in some of the webviews Tauri uses.
fn copy(text: &str) -> bool {
    let copy = || -> Option<bool> {
        let doc = web_sys::window()?.document()?.dyn_into::<web_sys::HtmlDocument>().ok()?;
        let area = doc.create_element("textarea").ok()?.dyn_into::<web_sys::HtmlTextAreaElement>().ok()?;
        area.set_value(text);
        let _ = area.set_attribute("style", "position: fixed; opacity: 0;");
        let body = doc.body()?;
        body.append_child(&area).ok()?;
        area.select();
        let done = doc.exec_command("copy").ok();
        area.remove();
        done
    };
    copy().unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setup_texts_carry_address_and_token() {
        let line = claude_code("http://127.0.0.1:1/mcp", "abc");
        assert!(line.contains(" altego http://127.0.0.1:1/mcp ") && line.ends_with("\"Authorization: Bearer abc\""));
        let file: serde_json::Value = serde_json::from_str(&servers_file("http://127.0.0.1:1/mcp", "abc")).unwrap();
        assert_eq!(file["mcpServers"]["altego"]["headers"]["Authorization"], "Bearer abc");
    }
}
