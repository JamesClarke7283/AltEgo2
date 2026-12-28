//! OSINT gadgets for AltEgo 2: AltEgo's equivalent of Maltego transforms.
//!
//! * [`catalog`] lists every provider and gadget as plain `const` data. It
//!   compiles for wasm, so the frontend builds its menus and settings page
//!   straight from it.
//! * `engine` (feature `native`) runs a gadget: most are declarative REST
//!   calls, the rest live in `native`.
//!
//! See [`model`] for the small request / output syntax the catalogue uses.

pub mod catalog;
pub mod model;

pub use catalog::{find, gadgets_for, is_a, providers};
pub use model::*;

#[cfg(feature = "native")]
mod engine;
#[cfg(feature = "native")]
mod expr;
#[cfg(feature = "native")]
mod native;
#[cfg(feature = "native")]
mod sign;

#[cfg(feature = "native")]
pub use engine::{request_urls, run};
