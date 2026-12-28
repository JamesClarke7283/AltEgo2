//! Running gadgets from `gadgets-general` and putting their results in the
//! graph.

use std::collections::BTreeMap;

use gadgets_general::{Found, Gadget, MATCH, Provider, RunRequest, SELF};
use indexmap::IndexMap;
use leptos::prelude::*;
use wasm_bindgen_futures::spawn_local;

use crate::gadgets::generate_run_id;
use crate::state::{Added, AppState, EntityType, GadgetPrompt, LoadingScreen, LookupRun, Node, NodeId};
use crate::tauri_bridge;

/// Start a gadget on a node, first asking for the values it needs.
pub fn start(state: AppState, provider: &'static Provider, gadget: &'static Gadget, node_id: NodeId) {
    if gadget.ask.is_empty() {
        run(state, provider, gadget, node_id, Vec::new());
    } else {
        state.gadget_prompt.set(Some(GadgetPrompt { gadget: gadget.id(provider), node_id }));
    }
}

/// Run a gadget. `extra` holds what the user filled in for `gadget.ask`.
pub fn run(
    state: AppState,
    provider: &'static Provider,
    gadget: &'static Gadget,
    node_id: NodeId,
    extra: Vec<(String, String)>,
) {
    let Some(node) = state.nodes.with_untracked(|m| m.get(&node_id).cloned()) else { return };
    let id = gadget.id(provider);

    // Asked again while it is still going: show that one.
    if extra.is_empty() {
        let running = state.lookup_runs.with_untracked(|runs| {
            runs.values()
                .find(|r| r.gadget == id && r.source_node_id == node_id && !r.finished.get_untracked())
                .map(|r| r.run_id.clone())
        });
        if running.is_some() {
            state.active_gadget_run.set(running);
            return;
        }
    }

    let mut properties: BTreeMap<String, String> = node.properties.clone().into_iter().collect();
    properties.extend(extra);
    let request = RunRequest {
        gadget: id.clone(),
        entity: node.entity_type.name(),
        value: node.primary_value().to_string(),
        properties,
    };

    let run_id = generate_run_id();
    let run = state.keep(|| LookupRun {
        run_id: run_id.clone(),
        gadget: id,
        title: gadget.label.to_string(),
        provider: provider.name,
        source_node_id: node_id,
        output: RwSignal::new(Default::default()),
        added: RwSignal::new(IndexMap::new()),
        finished: RwSignal::new(false),
        error: RwSignal::new(None),
    });
    state.lookup_runs.update(|m| {
        m.insert(run_id.clone(), run.clone());
    });
    state.active_gadget_run.set(Some(run_id.clone()));
    show_loading(state, &run_id, gadget.label, provider.name);

    spawn_local(async move {
        match tauri_bridge::gadget_run(&run_id, &request).await {
            Ok(mut output) => {
                output.results.iter_mut().for_each(known_type);
                run.output.set(output);
            }
            Err(e) => run.error.set(Some(e)),
        }
        run.finished.set(true);
        hide_loading(state, &run_id);
    });
}

pub fn show_loading(state: AppState, run_id: &str, title: &str, provider: &str) {
    state.loading.set(Some(LoadingScreen {
        run_id: run_id.into(),
        title: title.into(),
        provider: provider.into(),
        started: js_sys::Date::now(),
    }));
}

/// Take the loading screen down if it still belongs to this run.
pub fn hide_loading(state: AppState, run_id: &str) {
    if state.loading.with_untracked(|l| l.as_ref().is_some_and(|l| l.run_id == run_id)) {
        state.loading.set(None);
    }
}

/// Stop a run of either kind.
pub fn cancel(state: AppState, run_id: String) {
    hide_loading(state, &run_id);
    spawn_local(tauri_bridge::gadget_cancel(run_id));
}

// ------------------------------------------------------- results to graph

/// A transform server can return types AltEgo does not have. Keep those as
/// phrases that say what they were.
pub fn known_type(found: &mut Found) {
    if !is_annotation(found) && EntityType::from_name(&found.entity).is_none() {
        let kind = std::mem::replace(&mut found.entity, "Phrase".into());
        found.properties.push(("Original Type".into(), kind));
    }
}

/// Details for the node the gadget ran on, rather than a node of their own.
pub fn is_annotation(found: &Found) -> bool {
    found.entity == SELF || found.entity == MATCH
}

/// Add a result, or take it back if it is in the graph.
pub fn toggle(state: AppState, run: &LookupRun, index: usize) {
    let known = run.added.with_untracked(|m| m.get(&index).copied());
    if let Some(added) = known.filter(|a| state.nodes.with_untracked(|n| n.contains_key(&a.node))) {
        // Saved details stay; undo takes them back.
        let annotation = run.output.with_untracked(|o| o.results.get(index).is_some_and(is_annotation));
        if annotation {
            return;
        }
        if added.created {
            state.remove_node(added.node);
        } else if let Some(edge) = added.edge {
            state.remove_edge(edge);
        }
        // Several results may have led to the same node.
        run.added.update(|m| m.retain(|i, a| *i != index && !(added.created && a.node == added.node)));
        return;
    }
    add(state, run, &[index]);
}

/// Add every result not in the graph yet, as one undo step. Records that
/// only share the node's name are left for the user to pick from when there
/// are several.
pub fn add_all(state: AppState, run: &LookupRun) {
    let picks = run.output.with_untracked(|o| picks(&o.results));
    let picks: Vec<usize> = picks.into_iter().filter(|i| !is_added(state, run, *i, false)).collect();
    add(state, run, &picks);
}

pub fn picks(results: &[Found]) -> Vec<usize> {
    let matches = results.iter().filter(|f| f.entity == MATCH).count();
    (0..results.len()).filter(|i| results[*i].entity != MATCH || matches == 1).collect()
}

/// Is this result in the graph? `track` subscribes the caller to changes.
pub fn is_added(state: AppState, run: &LookupRun, index: usize, track: bool) -> bool {
    if track {
        run.added.track();
        state.nodes.track();
    }
    let added = run.added.with_untracked(|m| m.get(&index).copied());
    added.is_some_and(|a| state.nodes.with_untracked(|n| n.contains_key(&a.node)))
}

fn add(state: AppState, run: &LookupRun, indexes: &[usize]) {
    let source = run.source_node_id;
    if !state.nodes.with_untracked(|m| m.contains_key(&source)) {
        if let Some(w) = web_sys::window() {
            let _ = w.alert_with_message("The node this gadget ran on is gone, so there is nothing to attach results to.");
        }
        return;
    }
    let results = run.output.with_untracked(|o| o.results.clone());
    let done = insert(state, Some(source), &results, indexes);
    run.added.update(|m| m.extend(done));
}

/// Put the results at `indexes` in the graph as one undo step, connected to
/// `source` if there is one. What is there already gets reused.
pub fn insert(state: AppState, source: Option<NodeId>, results: &[Found], indexes: &[usize]) -> Vec<(usize, Added)> {
    if indexes.is_empty() {
        return Vec::new();
    }
    let origin = source.and_then(|id| state.nodes.with_untracked(|m| m.get(&id).map(|n| n.position)));
    // Without a source the middle of an empty canvas is as good as any place.
    let (origin, first) = origin.map_or((LONE, Some(LONE)), |o| (o, None));
    let mut taken: Vec<(f64, f64)> = state.nodes.with_untracked(|m| m.values().map(|n| n.position).collect());
    let mut slots = first.into_iter().chain(ring_slots(origin));
    let mut done: Vec<(usize, Added)> = Vec::new();

    state.with_transaction(|| {
        for &index in indexes {
            let Some(found) = results.get(index) else { continue };
            if is_annotation(found) {
                let Some(source) = source else { continue };
                annotate(state, source, found);
                done.push((index, Added { node: source, created: false, edge: None }));
                continue;
            }
            let Some(entity) = EntityType::from_name(&found.entity) else { continue };
            let existing = state.nodes.with_untracked(|m| m.values().find(|n| Some(n.id) != source && is_same(n, entity, found)).map(|n| n.id));
            let node = match existing {
                Some(id) => {
                    fill_blanks(state, id, found);
                    id
                }
                None => {
                    let pos = slots.find(|p| taken.iter().all(|t| (t.0 - p.0).hypot(t.1 - p.1) >= SPACING)).unwrap_or(origin);
                    taken.push(pos);
                    let mut props = vec![(entity.primary_key(), found.value.as_str())];
                    props.extend(found.properties.iter().map(|(k, v)| (k.as_str(), v.as_str())));
                    state.add_node_with_properties(entity, pos, &props)
                }
            };
            let edge = source.and_then(|s| state.add_edge(s, node));
            done.push((index, Added { node, created: existing.is_none(), edge }));
        }
    });
    done
}

/// Is this node what the result describes? Same type and name, and nothing
/// that identifies it (an id or a link) disagrees.
fn is_same(node: &Node, entity: EntityType, found: &Found) -> bool {
    node.entity_type == entity
        && node.primary_value().eq_ignore_ascii_case(&found.value)
        && found.properties.iter().filter(|(k, _)| k.ends_with("ID") || k.ends_with("URL")).all(|(k, v)| {
            node.properties.get(k).is_none_or(|have| have.is_empty() || have == v)
        })
}

fn fill_blanks(state: AppState, id: NodeId, found: &Found) {
    let blank: Vec<_> = state.nodes.with_untracked(|m| {
        let have = m.get(&id).map(|n| &n.properties);
        found.properties.iter().filter(|(k, _)| have.is_none_or(|h| h.get(k).is_none_or(|v| v.is_empty()))).cloned().collect()
    });
    for (k, v) in blank {
        state.update_node_property(id, &k, v);
    }
}

/// Save details on the node itself. Its name stays, and notes are added to
/// what is there.
fn annotate(state: AppState, id: NodeId, found: &Found) {
    let Some(node) = state.nodes.with_untracked(|m| m.get(&id).cloned()) else { return };
    for (key, value) in &found.properties {
        if key == node.entity_type.primary_key() && !node.primary_value().is_empty() {
            continue;
        }
        let have = node.properties.get(key).map(|v| v.trim()).unwrap_or("");
        let value = if key == "Notes" && !have.is_empty() {
            if have.contains(value.as_str()) {
                continue;
            }
            format!("{have} | {value}")
        } else {
            value.clone()
        };
        state.update_node_property(id, key, value);
    }
}

const SPACING: f64 = 105.0;
/// Where a node goes that belongs to no other.
const LONE: (f64, f64) = (460.0, 340.0);

/// Places for new nodes: rings around the source, each as full as the
/// spacing allows.
fn ring_slots(origin: (f64, f64)) -> impl Iterator<Item = (f64, f64)> {
    (1..60).flat_map(move |ring| {
        let radius = 150.0 + (ring - 1) as f64 * 115.0;
        // Points on a circle are a little closer than the arc between them.
        let count = (std::f64::consts::TAU * radius / (SPACING * 1.08)) as usize;
        (0..count).map(move |i| {
            let angle = (i as f64 + (ring % 2) as f64 * 0.5) / count as f64 * std::f64::consts::TAU - std::f64::consts::FRAC_PI_2;
            (origin.0 + radius * angle.cos(), origin.1 + radius * angle.sin())
        })
    })
}

/// Links in a result, for the "open" button: its own address first.
pub fn link(found: &Found) -> Option<String> {
    let web = |v: &str| v.starts_with("https://") || v.starts_with("http://");
    std::iter::once(&found.value)
        .chain(found.properties.iter().map(|(_, v)| v))
        .find(|v| web(v))
        .cloned()
        .or_else(|| matches!(found.entity.as_str(), "Website" | "Domain").then(|| format!("https://{}", found.value)))
}

/// Entity types the catalogue names that AltEgo does not have.
#[cfg(test)]
fn unknown_types() -> std::collections::HashSet<String> {
    use gadgets_general::Run;
    let coins = ["BTC", "BCH", "Dogecoin", "ETH", "LTC"];
    let mut bad = std::collections::HashSet::new();
    let mut check = |name: &str| {
        if name != "*" && name != SELF && name != MATCH && EntityType::from_name(name).is_none() {
            bad.insert(name.to_string());
        }
    };
    for g in gadgets_general::providers().iter().flat_map(|p| p.gadgets) {
        g.inputs.split(' ').for_each(&mut check);
        let Run::Rest { output, .. } = g.run else { continue };
        for rule in output.split(" ; ") {
            let Some((_, target)) = rule.split_once(" -> ") else { continue };
            let entity = target.split(" | ").next().unwrap().trim();
            if entity.contains("<entity|coin>") {
                coins.iter().for_each(|c| check(&entity.replace("<entity|coin>", c)));
            } else if entity != "<entity>" {
                check(entity);
            }
        }
    }
    bad
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_types_become_phrases() {
        let mut f = Found::new("Starship", "x");
        known_type(&mut f);
        assert_eq!(f, Found::new("Phrase", "x").with("Original Type", "Starship"));
        let mut f = Found::new("Domain", "a.example");
        known_type(&mut f);
        assert_eq!(f.entity, "Domain");
    }

    #[test]
    fn the_catalogue_only_names_real_entities() {
        let bad = unknown_types();
        assert!(bad.is_empty(), "{bad:?}");
    }

    #[test]
    fn ring_slots_keep_their_distance() {
        let slots: Vec<_> = ring_slots((10.0, 20.0)).take(500).collect();
        assert_eq!(slots.len(), 500);
        for (i, a) in slots.iter().enumerate() {
            for b in &slots[..i] {
                assert!((a.0 - b.0).hypot(a.1 - b.1) >= SPACING, "{a:?} {b:?}");
            }
        }
    }

    #[test]
    fn several_namesakes_are_left_to_the_user() {
        let one = [Found::new("Company", "x"), Found::new(MATCH, "y")];
        assert_eq!(picks(&one), [0, 1]);
        let two = [Found::new(MATCH, "y"), Found::new("Company", "x"), Found::new(MATCH, "y")];
        assert_eq!(picks(&two), [1]);
    }

    #[test]
    fn a_different_id_is_a_different_record() {
        let person = EntityType::Person;
        let mut node = Node { id: NodeId(1), entity_type: person, position: (0.0, 0.0), properties: person.default_properties() };
        node.properties.insert(person.primary_key().into(), "Jane Roe".into());
        node.properties.insert("Record ID".into(), "1".into());
        assert!(is_same(&node, person, &Found::new("Person", "jane roe").with("Record ID", "1")));
        assert!(!is_same(&node, person, &Found::new("Person", "Jane Roe").with("Record ID", "2")));
        assert!(!is_same(&node, EntityType::Judge, &Found::new("Judge", "Jane Roe")));
    }
}
