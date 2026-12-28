//! AltEgo 2 — Leptos (CSR) frontend.

pub mod actions;
pub mod app;
pub mod components;
pub mod entities;
pub mod gadgets;
pub mod hotkeys;
pub mod lookup;
mod mcp;
pub mod state;
pub mod tauri_bridge;
pub mod theme;

pub use app::App;
