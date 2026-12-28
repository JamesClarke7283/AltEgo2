//! Types shared by the catalogue, the runner and the frontend.
//!
//! ## Request syntax (`Run::Rest::request`)
//!
//! `[METHOD] path-or-url [<< body]`. The method defaults to GET. A path (or a
//! target starting with `?` or `&`) is joined to the provider's `base`. A body
//! starting with `{` or `[` is sent as JSON, anything else as a form.
//! Placeholders:
//!
//! * `<value>`: the node's name; `<prop:City>`: another property
//! * `<key:api_key>`: a credential of this provider, `<key:host=x.org>` with a
//!   default; `<limit>`: result limit; `<entity>`: the node's type
//! * `<value|filter|filter>`: filters, see `expr::apply_filter`
//!
//! Values are percent-encoded in URLs and forms unless the last filter is
//! `raw`, and JSON-escaped in JSON bodies.
//!
//! ## Output syntax (`Run::Rest::output`)
//!
//! Rules separated by ` ; `, each `[base : ]value -> Entity[ | Prop=value]…`.
//! A value is a JSON path (`data[].attributes.name`, `list[0]`,
//! `rows[type=A]`, `ports{}` for object keys) or a quoted template
//! (`'https://x.org/{id}'`), optionally followed by ` ~filter`. With a base,
//! the paths after it are relative to each element the base selects.
//! `<value…>` and `<entity…>` work here too.
//! The entity `@self` adds the properties to the node the gadget ran on.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// One credential (or setting) a provider needs.
#[derive(Clone, Copy, Debug)]
pub struct KeyField {
    pub id: &'static str,
    pub label: &'static str,
    /// Masked in the settings page.
    pub secret: bool,
    pub required: bool,
}

pub const fn key(id: &'static str, label: &'static str) -> KeyField {
    KeyField { id, label, secret: true, required: true }
}

impl KeyField {
    /// Not sensitive: a user name, an account id, a server address.
    pub const fn plain(mut self) -> Self {
        self.secret = false;
        self
    }
    /// The gadgets also work without it, usually with lower limits.
    pub const fn optional(mut self) -> Self {
        self.required = false;
        self
    }
}

/// A login step that returns a bearer token (OAuth 2 client credentials and
/// the like). If the provider also has `basic`, that goes to this step only.
#[derive(Clone, Copy, Debug)]
pub struct OAuth {
    pub token_url: &'static str,
    /// Form body, or JSON if it starts with `{`. May use `<key:…>`.
    pub form: &'static str,
}

/// Services that want each request signed with the user's secret, which itself
/// is never sent. The keys are named `id` and `secret`. See `sign.rs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    DarkOwl,
    Silobreaker,
    ThreatConnect,
}

/// A data source and its gadgets.
#[derive(Clone, Copy, Debug)]
pub struct Provider {
    pub id: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    /// Where the user gets a key, or the project page when none is needed.
    pub site: &'static str,
    pub base: &'static str,
    pub headers: &'static [(&'static str, &'static str)],
    /// Appended to every request's query string.
    pub query: &'static str,
    pub basic: Option<(&'static str, &'static str)>,
    pub oauth: Option<OAuth>,
    pub sign: Option<Sign>,
    /// Searches live and can take a minute or two to answer.
    pub slow: bool,
    pub keys: &'static [KeyField],
    pub gadgets: &'static [Gadget],
}

impl Provider {
    pub const NEW: Provider = Provider {
        id: "",
        name: "",
        about: "",
        site: "",
        base: "",
        headers: &[],
        query: "",
        basic: None,
        oauth: None,
        sign: None,
        slow: false,
        keys: &[],
        gadgets: &[],
    };
}

#[derive(Clone, Copy, Debug)]
pub enum Run {
    Rest { request: &'static str, output: &'static str },
    /// `name` or `name:argument`, dispatched in `native::run`.
    Native(&'static str),
}

/// One action on a node.
#[derive(Clone, Copy, Debug)]
pub struct Gadget {
    pub label: &'static str,
    /// Space-separated entity type names. Subtypes match too, so `Person`
    /// also covers `Judge`. `*` matches everything.
    pub inputs: &'static str,
    pub run: Run,
    /// Talks to the investigated host itself rather than to a third party.
    pub direct: bool,
    /// Extra values to ask the user for. They reach the gadget as properties.
    pub ask: &'static [&'static str],
}

pub const fn rest(
    label: &'static str,
    inputs: &'static str,
    request: &'static str,
    output: &'static str,
) -> Gadget {
    Gadget { label, inputs, run: Run::Rest { request, output }, direct: false, ask: &[] }
}

pub const fn native(label: &'static str, inputs: &'static str, call: &'static str) -> Gadget {
    Gadget { label, inputs, run: Run::Native(call), direct: false, ask: &[] }
}

impl Gadget {
    pub const fn direct(mut self) -> Self {
        self.direct = true;
        self
    }

    pub const fn ask(mut self, fields: &'static [&'static str]) -> Self {
        self.ask = fields;
        self
    }

    /// Stable id: provider, label and first input type.
    pub fn id(&self, provider: &Provider) -> String {
        let slug: String = self
            .label
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' })
            .collect();
        let first = self.inputs.split(' ').next().unwrap_or("*");
        format!("{}/{}/{}", provider.id, slug, first)
    }
}

/// What the frontend sends to run a gadget.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct RunRequest {
    pub gadget: String,
    /// Entity type name of the node.
    pub entity: String,
    pub value: String,
    pub properties: BTreeMap<String, String>,
}

/// One result: a node to add, or (entity [`SELF`] or [`MATCH`]) details for
/// the node the gadget ran on.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Found {
    pub entity: String,
    pub value: String,
    #[serde(default)]
    pub properties: Vec<(String, String)>,
    /// The properties hold nothing the service said, only fixed labels.
    #[serde(skip)]
    pub bare: bool,
}

/// The entity name that means "annotate the node the gadget ran on".
pub const SELF: &str = "@self";
/// A record with the same type and name as the node the gadget ran on. It may
/// be the same thing or a namesake, so the user decides.
pub const MATCH: &str = "@match";

impl Found {
    pub fn new(entity: &str, value: impl Into<String>) -> Self {
        Found { entity: entity.into(), value: value.into(), properties: Vec::new(), bare: false }
    }

    pub fn with(mut self, name: &str, value: impl Into<String>) -> Self {
        let value = value.into();
        if !value.is_empty() {
            self.properties.push((name.into(), value));
        }
        self
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct RunOutput {
    pub results: Vec<Found>,
    /// More were found than the result limit allows.
    pub truncated: bool,
}

/// Search engine behind the web-search gadgets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchEngine {
    /// Free, no key.
    #[default]
    DuckDuckGo,
    Brave,
}

/// Saved gadget settings. Lives only in the backend: the frontend gets a
/// [`SettingsView`], which never contains a secret.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// `provider.field` to value.
    pub keys: BTreeMap<String, String>,
    pub search_engine: SearchEngine,
    /// Most results one run may return.
    pub limit: u32,
}

pub const DEFAULT_LIMIT: u32 = 50;
pub const MAX_LIMIT: u32 = 500;

impl Settings {
    pub fn key(&self, provider: &str, field: &str) -> Option<&str> {
        self.keys
            .get(&format!("{provider}.{field}"))
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
    }

    pub fn limit(&self) -> usize {
        match self.limit {
            0 => DEFAULT_LIMIT as usize,
            n => n.min(MAX_LIMIT) as usize,
        }
    }

    pub fn view(&self) -> SettingsView {
        SettingsView {
            saved: self.keys.iter().filter(|(_, v)| !v.trim().is_empty()).map(|(k, _)| k.clone()).collect(),
            search_engine: self.search_engine,
            limit: self.limit() as u32,
        }
    }
}

/// Settings as the frontend sees them: which keys exist, not what they are.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingsView {
    pub saved: Vec<String>,
    pub search_engine: SearchEngine,
    pub limit: u32,
}

impl SettingsView {
    pub fn has(&self, provider: &str, field: &str) -> bool {
        self.saved.iter().any(|k| k.strip_prefix(provider).and_then(|r| r.strip_prefix('.')) == Some(field))
    }

    /// Every key this provider cannot work without has been saved.
    pub fn is_ready(&self, provider: &Provider) -> bool {
        provider.keys.iter().all(|k| !k.required || self.has(provider.id, k.id))
    }
}
