//! The window's side of the MCP server: it holds the graph, so requests from
//! connected apps to read or change it end up here. The server itself is
//! `src-tauri/src/mcp.rs`.

use std::collections::{BTreeMap, HashSet};

use futures::StreamExt;
use gadgets_general::{Found, RunRequest};
use leptos::prelude::*;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use wasm_bindgen_futures::spawn_local;

use crate::lookup;
use crate::state::{Added, AppState, Edge, EdgeId, EntityType, Node, NodeId, Selection};
use crate::tauri_bridge;

#[derive(Deserialize)]
struct McpRequest {
    id: u64,
    op: String,
    /// JSON.
    args: String,
}

type Answer = Result<Value, String>;

const DEFAULT_NODES: usize = 200;
const MAX_NODES: usize = 1000;

pub fn install(state: AppState) {
    spawn_local(async move {
        let mut requests = match tauri_wasm_rs::api::event::listen::<McpRequest>("mcp-request").await {
            Ok(s) => s,
            Err(e) => return log::error!("[mcp] cannot listen: {e:?}"),
        };
        while let Some(event) = requests.next().await {
            let McpRequest { id, op, args } = event.payload;
            let answer = handle(state, &op, &args);
            tauri_bridge::mcp_reply(id, answer.map(|v| v.to_string())).await;
        }
    });
}

fn handle(state: AppState, op: &str, args: &str) -> Answer {
    match op {
        "get_graph" => get_graph(state, parse(args)?),
        "get_node" => get_node(state, parse(args)?),
        "list_entity_types" => list_entity_types(parse(args)?),
        "add_nodes" => add_nodes(state, parse(args)?),
        "add_results" => add_results(state, parse(args)?),
        "connect_nodes" => connect_nodes(state, parse(args)?),
        "update_node" => update_node(state, parse(args)?),
        "remove" => remove(state, parse(args)?),
        _ => Err(format!("Unknown request {op}")),
    }
}

fn parse<T: DeserializeOwned>(args: &str) -> Result<T, String> {
    serde_json::from_str(args).map_err(|e| e.to_string())
}

/// Look a node up, or say that there is none.
fn node(state: AppState, id: NodeId) -> Result<Node, String> {
    state.nodes.with_untracked(|m| m.get(&id).cloned()).ok_or(format!("There is no node {}.", id.0))
}

/// An entity type by its name, or by how it is called in the palette.
fn entity(name: &str) -> Result<EntityType, String> {
    let name = name.trim();
    EntityType::from_name(name)
        .or_else(|| EntityType::ALL.iter().copied().find(|e| e.name().eq_ignore_ascii_case(name) || e.label().eq_ignore_ascii_case(name)))
        .ok_or_else(|| format!("There is no entity type {name}. Look for one with `list_entity_types`."))
}

// --------------------------------------------------------------- reading

#[derive(Deserialize)]
struct GetGraph {
    query: String,
    entity_type: Option<String>,
    offset: usize,
    limit: Option<usize>,
}

fn show_node(n: &Node) -> Value {
    let details: BTreeMap<&String, &String> =
        n.properties.iter().filter(|(k, v)| *k != n.entity_type.primary_key() && !v.trim().is_empty()).collect();
    json!({"id": n.id.0, "entity_type": n.entity_type.name(), "value": n.primary_value(), "properties": details})
}

fn show_link(e: &Edge) -> Value {
    let mut out = json!({"id": e.id.0, "from": e.from.0, "to": e.to.0});
    if let Some(label) = &e.label {
        out["label"] = label.as_str().into();
    }
    out
}

fn get_graph(state: AppState, args: GetGraph) -> Answer {
    let kind = args.entity_type.as_deref().map(entity).transpose()?;
    let query = args.query.trim().to_lowercase();
    let limit = args.limit.unwrap_or(DEFAULT_NODES).min(MAX_NODES);
    let (total, shown) = state.nodes.with_untracked(|m| {
        let matching: Vec<&Node> = m
            .values()
            .filter(|n| kind.is_none_or(|k| n.entity_type == k))
            .filter(|n| query.is_empty() || n.properties.values().any(|v| v.to_lowercase().contains(&query)))
            .collect();
        (matching.len(), matching.into_iter().skip(args.offset).take(limit).cloned().collect::<Vec<_>>())
    });
    let ids: HashSet<NodeId> = shown.iter().map(|n| n.id).collect();
    let links: Vec<Value> =
        state.edges.with_untracked(|m| m.values().filter(|e| ids.contains(&e.from) || ids.contains(&e.to)).map(show_link).collect());
    let mut out = json!({"matching_nodes": total, "nodes": shown.iter().map(show_node).collect::<Vec<_>>(), "links": links});
    if let Selection::Node(id) = state.selection.get_untracked() {
        out["selected_node"] = id.0.into();
    }
    Ok(out)
}

#[derive(Deserialize)]
struct ById {
    id: NodeId,
}

/// A node as a gadget wants it.
fn get_node(state: AppState, args: ById) -> Answer {
    let n = node(state, args.id)?;
    let request = RunRequest {
        gadget: String::new(),
        entity: n.entity_type.name(),
        value: n.primary_value().to_string(),
        properties: n.properties.into_iter().collect(),
    };
    serde_json::to_value(request).map_err(|e| e.to_string())
}

#[derive(Deserialize)]
struct ListTypes {
    query: String,
}

fn list_entity_types(args: ListTypes) -> Answer {
    if args.query.trim().is_empty() {
        let mut by_category: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        for e in EntityType::ALL {
            by_category.entry(e.category().label()).or_default().push(e.name());
        }
        return Ok(json!(by_category));
    }
    let found = EntityType::ALL.iter().filter(|e| e.matches(&args.query) || e.name().to_lowercase().contains(&args.query.trim().to_lowercase()));
    Ok(found
        .map(|e| {
            let properties: Vec<String> = e.default_properties().into_keys().collect();
            json!({"entity_type": e.name(), "label": e.label(), "category": e.category().label(), "properties": properties})
        })
        .collect())
}

// -------------------------------------------------------------- changing

#[derive(Deserialize)]
struct NewNode {
    entity_type: String,
    value: String,
    properties: BTreeMap<String, String>,
    connect_to: Option<NodeId>,
}

#[derive(Deserialize)]
struct AddNodes {
    nodes: Vec<NewNode>,
}

fn show_added(state: AppState, added: &Added) -> Value {
    let mut out = json!({"id": added.node.0, "new": added.created});
    if let Ok(n) = node(state, added.node) {
        out["entity_type"] = n.entity_type.name().into();
        out["value"] = n.primary_value().into();
    }
    out
}

fn add_nodes(state: AppState, args: AddNodes) -> Answer {
    // Check everything first, so that a mistake leaves no half-done change.
    let mut ready = Vec::new();
    for n in args.nodes {
        let kind = entity(&n.entity_type)?;
        if n.value.trim().is_empty() {
            return Err(format!("A {} needs a value.", kind.name()));
        }
        if let Some(id) = n.connect_to {
            node(state, id)?;
        }
        let mut found = Found::new(&kind.name(), n.value.trim());
        found.properties = n.properties.into_iter().filter(|(k, _)| k != kind.primary_key()).collect();
        ready.push((n.connect_to, found));
    }
    if ready.is_empty() {
        return Ok(json!([]));
    }
    let added: Vec<_> = state.with_transaction(|| {
        ready.iter().flat_map(|(source, found)| lookup::insert(state, *source, std::slice::from_ref(found), &[0])).collect()
    });
    Ok(added.iter().map(|(_, a)| show_added(state, a)).collect())
}

#[derive(Deserialize)]
struct AddResults {
    source: NodeId,
    results: Vec<Found>,
}

/// What a gadget found, the same way the results panel adds it.
fn add_results(state: AppState, mut args: AddResults) -> Answer {
    node(state, args.source)?;
    args.results.iter_mut().for_each(lookup::known_type);
    let picks = lookup::picks(&args.results);
    let added = lookup::insert(state, Some(args.source), &args.results, &picks);
    Ok(added.iter().map(|(_, a)| show_added(state, a)).collect())
}

#[derive(Deserialize)]
struct NewLink {
    from: NodeId,
    to: NodeId,
    label: Option<String>,
}

#[derive(Deserialize)]
struct ConnectNodes {
    links: Vec<NewLink>,
}

fn connect_nodes(state: AppState, args: ConnectNodes) -> Answer {
    for l in &args.links {
        node(state, l.from)?;
        node(state, l.to)?;
        if l.from == l.to {
            return Err(format!("Node {} cannot be linked to itself.", l.from.0));
        }
    }
    if args.links.is_empty() {
        return Ok(json!([]));
    }
    let ids: Vec<EdgeId> = state.with_transaction(|| {
        args.links
            .into_iter()
            .filter_map(|l| {
                let between = |e: &Edge| (e.from, e.to) == (l.from, l.to) || (e.from, e.to) == (l.to, l.from);
                let id = state
                    .add_edge(l.from, l.to)
                    .or_else(|| state.edges.with_untracked(|m| m.values().find(|e| between(e)).map(|e| e.id)))?;
                if let Some(label) = l.label {
                    state.edges.update(|m| {
                        if let Some(e) = m.get_mut(&id) {
                            e.label = Some(label.trim().to_string()).filter(|t| !t.is_empty());
                        }
                    });
                    state.mark_dirty();
                }
                Some(id)
            })
            .collect()
    });
    Ok(state.edges.with_untracked(|m| ids.iter().filter_map(|id| m.get(id)).map(show_link).collect()))
}

#[derive(Deserialize)]
struct UpdateNode {
    id: NodeId,
    properties: BTreeMap<String, String>,
}

fn update_node(state: AppState, args: UpdateNode) -> Answer {
    node(state, args.id)?;
    if !args.properties.is_empty() {
        state.push_undo_snapshot();
        for (key, value) in args.properties {
            state.update_node_property(args.id, &key, value);
        }
    }
    node(state, args.id).map(|n| show_node(&n))
}

#[derive(Deserialize)]
struct Remove {
    nodes: Vec<NodeId>,
    links: Vec<EdgeId>,
}

fn remove(state: AppState, args: Remove) -> Answer {
    for id in &args.nodes {
        node(state, *id)?;
    }
    if let Some(id) = args.links.iter().copied().find(|id| !state.edges.with_untracked(|m| m.contains_key(id))) {
        return Err(format!("There is no link {}.", id.0));
    }
    if args.nodes.is_empty() && args.links.is_empty() {
        return Err("Say which nodes or links to remove.".into());
    }
    state.with_transaction(|| {
        args.links.iter().for_each(|id| {
            state.remove_edge(*id);
        });
        args.nodes.iter().for_each(|id| {
            state.remove_node(*id);
        });
    });
    Ok(json!({"nodes_left": state.nodes.with_untracked(|m| m.len()), "links_left": state.edges.with_untracked(|m| m.len())}))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_state(test: impl FnOnce(AppState)) {
        let owner = Owner::new();
        owner.with(|| test(AppState::new()));
    }

    fn ask(state: AppState, op: &str, args: Value) -> Answer {
        handle(state, op, &args.to_string())
    }

    fn new(kind: &str, value: &str, to: Option<u64>) -> Value {
        json!({"entity_type": kind, "value": value, "properties": {}, "connect_to": to})
    }

    #[test]
    fn an_app_can_build_and_change_a_graph() {
        with_state(|s| {
            let added = ask(s, "add_nodes", json!({"nodes": [new("Person", "Jane Roe", None), new("domain", "acme.example", None)]})).unwrap();
            assert_eq!(added[1], json!({"id": 2, "new": true, "entity_type": "Domain", "value": "acme.example"}));
            // Known nodes are reused, and connected.
            let again = ask(s, "add_nodes", json!({"nodes": [new("Domain", "ACME.example", Some(1))]})).unwrap();
            assert_eq!((again[0]["id"].as_u64(), again[0]["new"].as_bool()), (Some(2), Some(false)));
            let link = ask(s, "connect_nodes", json!({"links": [{"from": 2, "to": 1, "label": "owns"}]})).unwrap();
            assert_eq!(link, json!([{"id": 1, "from": 1, "to": 2, "label": "owns"}]));
            let node = ask(s, "update_node", json!({"id": 1, "properties": {"Notes": "met once"}})).unwrap();
            assert_eq!(node["properties"], json!({"Notes": "met once"}));

            let all = json!({"query": "", "entity_type": null, "offset": 0, "limit": null});
            let graph = ask(s, "get_graph", all.clone()).unwrap();
            assert_eq!((graph["matching_nodes"].as_u64(), graph["links"].as_array().unwrap().len()), (Some(2), 1));
            let some = ask(s, "get_graph", json!({"query": "MET", "entity_type": "Person", "offset": 0, "limit": 5})).unwrap();
            assert_eq!(some["nodes"][0]["value"], "Jane Roe");

            assert_eq!(ask(s, "remove", json!({"nodes": [1], "links": []})).unwrap(), json!({"nodes_left": 1, "links_left": 0}));
            assert!(s.undo());
            assert_eq!(ask(s, "get_graph", all).unwrap(), graph, "one undo brings back node and link");
        });
    }

    #[test]
    fn a_mistake_changes_nothing() {
        with_state(|s| {
            for (op, args) in [
                ("add_nodes", json!({"nodes": [new("Person", "A", None), new("Starship", "B", None)]})),
                ("add_nodes", json!({"nodes": [new("Person", "A", None), new("Person", " ", None)]})),
                ("add_nodes", json!({"nodes": [new("Person", "A", Some(7))]})),
                ("connect_nodes", json!({"links": [{"from": 1, "to": 2, "label": null}]})),
                ("remove", json!({"nodes": [1], "links": []})),
                ("remove", json!({"nodes": [], "links": []})),
                ("nonsense", json!({})),
            ] {
                assert!(ask(s, op, args.clone()).is_err(), "{op} {args}");
            }
            assert!(s.nodes.with_untracked(|m| m.is_empty()) && !s.undo() && !s.is_dirty.get_untracked());
        });
    }

    #[test]
    fn gadget_results_go_in_like_from_the_panel() {
        with_state(|s| {
            ask(s, "add_nodes", json!({"nodes": [new("Website", "acme.example", None)]})).unwrap();
            let results = json!([
                {"entity": "BuiltWithTechnology", "value": "nginx", "properties": [["Version", "1.24"]]},
                {"entity": "Starship", "value": "x", "properties": []},
                {"entity": "@self", "value": "", "properties": [["Status", "up"]]},
            ]);
            let added = ask(s, "add_results", json!({"source": 1, "results": results})).unwrap();
            assert_eq!(added.as_array().unwrap().len(), 3);
            assert_eq!(added[1]["entity_type"], "Phrase");
            let site = node(s, NodeId(1)).unwrap();
            assert_eq!(site.properties["Status"], "up");
            assert!(s.undo() && s.nodes.with_untracked(|m| m.len()) == 1);
        });
    }

    #[test]
    fn types_can_be_looked_up() {
        let all = list_entity_types(ListTypes { query: String::new() }).unwrap();
        assert!(all["Infrastructure"].as_array().unwrap().contains(&"Domain".into()));
        let some = list_entity_types(ListTypes { query: "BuiltWithTech".into() }).unwrap();
        assert_eq!(some[0]["properties"][0], "Technology");
        assert_eq!(entity("email address").unwrap(), EntityType::EmailAddress);
    }
}
