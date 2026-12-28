//! Reads STIX 2 threat intelligence, from a file or pasted text, and turns
//! its objects into AltEgo's own entities. Nothing is sent anywhere.

use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

use super::{Res, files};
use crate::engine::{Ctx, MAX_BODY, fetch};
use crate::model::Found;

pub async fn objects(ctx: &Ctx<'_>, from: &str) -> Res {
    let body = if from == "text" { ctx.value().as_bytes().to_vec() } else { load(ctx).await? };
    let doc: Value = serde_json::from_slice(&body).map_err(|_| "This is not STIX 2: it must be JSON. STIX 1 (XML) is not supported.")?;
    parse(&doc)
}

/// The file on this computer if the node names one, otherwise its URL.
async fn load(ctx: &Ctx<'_>) -> Result<Vec<u8>, String> {
    let local = [ctx.prop("Path"), Some(ctx.value())].into_iter().flatten().find(|p| std::path::Path::new(p).is_absolute());
    let Some(path) = local else { return Ok(fetch(ctx, files::file_url(ctx)?).await?.1) };
    let fail = |e: std::io::Error| format!("{path} could not be read: {e}");
    let info = std::fs::metadata(path).map_err(fail)?;
    if !info.is_file() {
        return Err(format!("{path} is not a file."));
    }
    if info.len() > MAX_BODY as u64 {
        return Err("This file is too large to process.".into());
    }
    std::fs::read(path).map_err(fail)
}

fn parse(doc: &Value) -> Res {
    // A bundle, a TAXII answer, a bare list or a single object.
    let list: Vec<&Value> = match doc.get("objects").unwrap_or(doc) {
        Value::Array(a) => a.iter().collect(),
        // STIX 2.0 observed data keeps its parts in an object.
        Value::Object(o) if doc.get("objects").is_some() => o.values().collect(),
        one => vec![one],
    };
    if !list.iter().any(|o| o["type"].is_string()) {
        return Err("No STIX objects were found.".into());
    }
    let mut out = Vec::new();
    for o in list {
        object(o, &mut out);
    }
    Ok(out)
}

fn text<'a>(o: &'a Value, key: &str) -> &'a str {
    o[key].as_str().unwrap_or_default()
}

fn joined(v: &Value) -> String {
    v.as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join(", ")
}

fn object(o: &Value, out: &mut Vec<Found>) {
    if o["revoked"] == true {
        return;
    }
    let (name, about) = (text(o, "name"), text(o, "description"));
    let named = |entity: &str| Found::new(entity, name).with("Notes", about);
    let external = |source: &str| {
        let refs = o["external_references"].as_array();
        refs.into_iter().flatten().find(|r| text(r, "source_name").starts_with(source)).map(|r| text(r, "external_id")).unwrap_or_default()
    };
    let found = match text(o, "type") {
        "indicator" => {
            pattern(text(o, "pattern"), if name.is_empty() { about } else { name }, out);
            return;
        }
        "observed-data" => {
            // Version 2.1 lists its parts as separate objects instead.
            for part in o["objects"].as_object().into_iter().flat_map(|m| m.values()) {
                object(part, out);
            }
            return;
        }
        "threat-actor" | "intrusion-set" => named("Gang").with("Known Aliases", joined(&o["aliases"])).with("Activities", joined(&o["goals"])),
        "malware" if o["is_family"] == true => named("MalwareFamily").with("Type", joined(&o["malware_types"])),
        "malware" => named("Malware").with("Type", joined(&o["malware_types"])),
        "tool" => named("Software").with("Version", text(o, "tool_version")),
        "attack-pattern" => named("AttackPattern").with("ATT&CK ID", external("mitre")),
        "vulnerability" => {
            let id = external("cve");
            Found::new("CVE", if id.is_empty() { name } else { id }).with("Notes", about)
        }
        "infrastructure" => named("MalwareInfrastructure").with("Type", joined(&o["infrastructure_types"])),
        "campaign" | "incident" => named("Incident").with("Date", text(o, "first_seen").split('T').next().unwrap_or_default()),
        "report" | "grouping" => named("Document").with("Published", text(o, "published").split('T').next().unwrap_or_default()),
        "identity" => named(if text(o, "identity_class") == "individual" { "Person" } else { "Organization" }),
        "location" => {
            let place = [name, text(o, "city"), text(o, "region"), text(o, "country")].into_iter().find(|p| !p.is_empty()).unwrap_or_default();
            Found::new("Location", place).with("Country", text(o, "country")).with("Notes", about)
        }
        "note" | "opinion" => Found::new("Phrase", [text(o, "content"), text(o, "explanation")].concat()),
        "software" => named("Software").with("Version", text(o, "version")).with("Vendor", text(o, "vendor")),
        "user-account" => {
            let login = [text(o, "account_login"), text(o, "user_id"), text(o, "display_name")].into_iter().find(|p| !p.is_empty()).unwrap_or_default();
            Found::new("Alias", login).with("Platform", text(o, "account_type"))
        }
        "autonomous-system" => {
            if let Some(n) = o["number"].as_u64() {
                out.push(Found::new("AS", n.to_string()).with("Description", name));
            }
            return;
        }
        "x509-certificate" => {
            Found::new("X509Certificate", text(o, "subject")).with("Issuer", text(o, "issuer")).with("Serial Number", text(o, "serial_number"))
        }
        "email-message" => Found::new("Phrase", text(o, "subject")).with("Source", "Email subject"),
        "file" => {
            for (kind, v) in o["hashes"].as_object().into_iter().flatten() {
                if let Some(v) = v.as_str() {
                    out.push(Found::new("Hash", v).with("Algorithm", kind.as_str()).with("Notes", name));
                }
            }
            Found::new("File", name)
        }
        kind => {
            if let Some(f) = observable(kind, "value", text(o, "value")) {
                out.push(f);
            }
            return;
        }
    };
    out.push(found);
}

/// `[domain-name:value = 'bad.example' OR file:hashes.'SHA-256' = '…']`
fn pattern(pattern: &str, note: &str, out: &mut Vec<Found>) {
    static TERM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"([a-z0-9][a-z0-9-]*):([\w.'\-\[\]*]+)\s*=\s*'((?:[^'\\]|\\.)*)'").expect("valid pattern"));
    for c in TERM.captures_iter(pattern) {
        let value = c[3].replace("\\'", "'").replace("\\\\", "\\");
        out.extend(observable(&c[1], &c[2], &value).map(|f| f.with("Notes", note)));
    }
}

fn observable(kind: &str, path: &str, value: &str) -> Option<Found> {
    let range = value.contains('/') && !value.ends_with("/32") && !value.ends_with("/128");
    let ip = value.split('/').next().unwrap_or_default();
    let (entity, value) = match (kind, path) {
        ("domain-name", "value") => ("DNSName", value),
        ("ipv4-addr" | "ipv6-addr", "value") if range => ("Netblock", value),
        ("ipv4-addr", "value") => ("IPv4Address", ip),
        ("ipv6-addr", "value") => ("IPv6Address", ip),
        ("url", "value") => ("URL", value),
        ("email-addr", "value") => ("EmailAddress", value),
        ("email-message", p) if p.ends_with("_ref.value") => ("EmailAddress", value),
        ("email-message", "subject") => ("Phrase", value),
        ("mac-addr", "value") => ("MacAddress", value),
        ("file", "name") => ("File", value),
        ("file", p) if p.starts_with("hashes.") => {
            let kind = p["hashes.".len()..].trim_matches('\'');
            return Some(Found::new("Hash", value).with("Algorithm", kind));
        }
        ("autonomous-system", "number") => ("AS", value),
        ("user-account", _) => ("Alias", value),
        ("software", "name") => ("Software", value),
        ("mutex", "name") => return Some(Found::new("Phrase", value).with("Source", "Mutex")),
        ("windows-registry-key", "key") => return Some(Found::new("Phrase", value).with("Source", "Registry key")),
        _ => return None,
    };
    Some(Found::new(entity, value))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn pairs(doc: Value) -> Vec<(String, String)> {
        parse(&doc).unwrap().into_iter().map(|f| (f.entity, f.value)).filter(|p| !p.1.is_empty()).collect()
    }

    #[test]
    fn bundle() {
        let got = pairs(json!({"type": "bundle", "objects": [
            {"type": "indicator", "name": "C2", "pattern": "[domain-name:value = 'bad.example' OR ipv4-addr:value = '192.0.2.0/24'] AND [file:hashes.'SHA-256' = 'ab12' AND file:name = 'it\\'s.exe']"},
            {"type": "intrusion-set", "name": "Example Bear", "aliases": ["EB"]},
            {"type": "vulnerability", "name": "Log hole", "external_references": [{"source_name": "cve", "external_id": "CVE-2021-44228"}]},
            {"type": "autonomous-system", "number": 64500},
            {"type": "identity", "name": "Jane Roe", "identity_class": "individual"},
            {"type": "malware", "name": "Gone", "revoked": true},
            {"type": "observed-data", "objects": {"0": {"type": "ipv4-addr", "value": "198.51.100.7/32"}}},
            {"type": "relationship", "relationship_type": "uses"},
        ]}));
        let want = [
            ("DNSName", "bad.example"), ("Netblock", "192.0.2.0/24"), ("Hash", "ab12"), ("File", "it's.exe"), ("Gang", "Example Bear"),
            ("CVE", "CVE-2021-44228"), ("AS", "64500"), ("Person", "Jane Roe"), ("IPv4Address", "198.51.100.7"),
        ];
        assert_eq!(got, want.map(|(a, b)| (a.to_string(), b.to_string())));
    }

    #[test]
    fn other_json_is_refused() {
        assert!(parse(&json!({"a": 1})).is_err());
        assert_eq!(pairs(json!({"type": "url", "value": "https://bad.example/x"})), [("URL".to_string(), "https://bad.example/x".to_string())]);
    }
}
